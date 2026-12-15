use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, Entity, Subscription, Task};

use crate::input::hold::{HoldDetector, HoldEffect, HoldInput, Readiness};
use crate::model::{AppModel, UiCommand};
use crate::platform::{Permission, PermissionState, Platform};
use crate::session::capture::ActiveCapture;
use crate::session::state::{Failure, Session, SessionCommand, SessionEvent, SessionState};
use crate::settings::AppSettings;
use crate::transcription::{CancelToken, Transcriber};
use crate::ui::tray::missing_permission;

pub struct Coordinator {
    pub(super) model: Entity<AppModel>,
    pub(super) platform: Platform,
    pub(super) session: Session,
    pub(super) detector: HoldDetector,
    pub(super) transcriber: Arc<Mutex<Option<Transcriber>>>,
    pub(super) capture: Option<ActiveCapture>,
    pub(super) capture_id: u64,
    pub(super) outcome_id: u64,
    pub(super) load_id: u64,
    pub(super) downloads: HashMap<String, CancelToken>,
    pub(super) key_pump: Option<Task<()>>,
    pub(super) key_error: Option<String>,
    pub(super) permission_notice: Option<String>,
    arming_for: Option<Instant>,
    _subscription: Subscription,
    _refresh: Option<Task<()>>,
}

impl Coordinator {
    pub fn new(model: Entity<AppModel>, platform: Platform, cx: &mut Context<Self>) -> Self {
        let settings = model.read(cx).settings.clone();
        let subscription = cx.subscribe(&model, |this: &mut Self, _, command: &UiCommand, cx| {
            this.on_command(command.clone(), cx)
        });
        let mut this = Coordinator {
            model,
            platform,
            session: Session::new(settings.monitoring),
            detector: HoldDetector::new(settings.assignments(), settings.monitoring),
            transcriber: Arc::new(Mutex::new(None)),
            capture: None,
            capture_id: 0,
            outcome_id: 0,
            load_id: 0,
            downloads: HashMap::new(),
            key_pump: None,
            key_error: None,
            permission_notice: None,
            arming_for: None,
            _subscription: subscription,
            _refresh: None,
        };
        this.apply_start_at_login(settings.start_at_login, cx);
        this.refresh_installed(cx);
        this.refresh_permissions(cx);
        this.start_keys(cx);
        this.activate_initial(cx);
        this._refresh = Some(this.spawn_refresh(cx));
        this
    }

    pub fn start(model: Entity<AppModel>, platform: Platform, cx: &mut App) -> Entity<Coordinator> {
        cx.new(|cx| Coordinator::new(model, platform, cx))
    }

    pub(super) fn settings(&self, cx: &App) -> AppSettings {
        self.model.read(cx).settings.clone()
    }

    pub(super) fn change_settings(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut AppSettings),
    ) {
        let saved = self.model.update(cx, |model, cx| {
            change(&mut model.settings);
            cx.notify();
            model.settings.save()
        });
        if let Err(error) = saved {
            self.set_notice(Some(format!("Settings could not be saved: {error}")), cx);
        }
    }

    pub(super) fn set_notice(&mut self, notice: Option<String>, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            if model.notice != notice {
                model.notice = notice;
                cx.notify();
            }
        });
    }

    pub(super) fn permission(&self, permission: Permission) -> PermissionState {
        self.platform.permissions.state(permission)
    }

    pub(super) fn update_readiness(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let readiness = if let Some(permission) = missing_permission(model) {
            Readiness::Blocked(Failure::PermissionMissing(permission))
        } else if model.backend.is_none() {
            Readiness::Blocked(Failure::ModelNotReady)
        } else {
            Readiness::Ready
        };
        self.detector.handle(HoldInput::ReadinessChanged(readiness));
    }

    pub(super) fn feed(&mut self, input: HoldInput, cx: &mut Context<Self>) {
        let outcome = self.detector.handle(input);
        if let Some(deadline) = outcome.arming_deadline
            && self.arming_for != Some(deadline)
        {
            self.arming_for = Some(deadline);
            let wait = deadline.saturating_duration_since(Instant::now());
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |this, cx| {
                    this.feed(HoldInput::ArmingElapsed { at: Instant::now() }, cx)
                });
            })
            .detach();
        }
        for effect in outcome.effects {
            match effect {
                HoldEffect::HoldStarted { language, .. } => {
                    self.dispatch(SessionEvent::HoldStarted(language), cx)
                }
                HoldEffect::HoldEnded { held_for } => {
                    self.dispatch(SessionEvent::HoldEnded { held_for }, cx)
                }
                HoldEffect::Cancelled(_) => self.dispatch(SessionEvent::Cancelled, cx),
                HoldEffect::ExplainNotReady(failure) => {
                    self.dispatch(SessionEvent::NotReady(failure), cx)
                }
                HoldEffect::ToggleMonitoring => self.toggle_monitoring(cx),
            }
        }
    }

    pub(super) fn dispatch(&mut self, event: SessionEvent, cx: &mut Context<Self>) {
        let commands = self.session.handle(event);
        let state = self.session.state().clone();
        self.detector
            .handle(HoldInput::SessionChanged(state.clone()));
        self.model.update(cx, |model, cx| {
            if model.session != state {
                if !matches!(state, SessionState::Recording { .. }) {
                    model.level = 0.0;
                }
                model.session = state;
                cx.notify();
            }
        });
        for command in commands {
            self.execute(command, cx);
        }
    }

    fn execute(&mut self, command: SessionCommand, cx: &mut Context<Self>) {
        match command {
            SessionCommand::StartCapture(_) => self.start_capture(cx),
            SessionCommand::FinishCapture { language } => self.finish_capture(language, cx),
            SessionCommand::DiscardCapture => self.discard_capture(),
            SessionCommand::Deliver(text) => self.deliver_text(text, cx),
            SessionCommand::ExpireOutcomeAfter(after) => self.expire_outcome_after(after, cx),
        }
    }

    fn expire_outcome_after(&mut self, after: Duration, cx: &mut Context<Self>) {
        self.outcome_id += 1;
        let outcome = self.outcome_id;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            let _ = this.update(cx, |this, cx| {
                if this.outcome_id == outcome {
                    this.dispatch(SessionEvent::OutcomeExpired, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn toggle_monitoring(&mut self, cx: &mut Context<Self>) {
        let monitoring = self.settings(cx).monitoring.toggled();
        self.change_settings(cx, |settings| settings.monitoring = monitoring);
        self.apply_monitoring(monitoring, cx);
    }

    pub(super) fn apply_monitoring(
        &mut self,
        monitoring: crate::settings::Monitoring,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(SessionEvent::MonitoringChanged(monitoring), cx);
        self.feed(HoldInput::MonitoringChanged(monitoring), cx);
    }
}

pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = flume::bounded(1);
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver.recv_async().await.ok()
}
