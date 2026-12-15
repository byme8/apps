use std::time::Duration;

use crate::audio::policy::NoInputReason;
use crate::language::Language;
use crate::platform::Permission;
use crate::settings::Monitoring;
use crate::tuning;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    PermissionMissing(Permission),
    NoInputDevice(NoInputReason),
    CaptureFailed(String),
    InputDeviceDisappeared,
    ModelNotReady,
    TranscriptionFailed(String),
    DeliveryFailed(String),
}

impl Failure {
    pub fn message(&self) -> String {
        match self {
            Failure::PermissionMissing(permission) => {
                let name = match permission {
                    Permission::Accessibility => "Accessibility",
                    Permission::InputMonitoring => "Input Monitoring",
                    Permission::Microphone => "Microphone",
                };
                format!("{name} permission is missing.")
            }
            Failure::NoInputDevice(reason) => reason.message(),
            Failure::CaptureFailed(detail) => format!("Could not start recording: {detail}"),
            Failure::InputDeviceDisappeared => {
                "Recording stopped: the input device disconnected.".to_owned()
            }
            Failure::ModelNotReady => "No transcription model is ready.".to_owned(),
            Failure::TranscriptionFailed(detail) => format!("Transcription failed: {detail}"),
            Failure::DeliveryFailed(detail) => detail.clone(),
        }
    }
}

const NOTHING_HEARD_VISIBLE_FOR: Duration = Duration::from_millis(1500);
const FAILURE_VISIBLE_FOR: Duration = Duration::from_secs(4);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    Paused,
    Idle,
    Recording { language: Language },
    Transcribing { language: Language },
    Delivering,
    NothingHeard,
    Failed(Failure),
    Recovery { text: String, reason: String },
}

impl SessionState {
    pub fn resting(monitoring: Monitoring) -> SessionState {
        match monitoring {
            Monitoring::Active => SessionState::Idle,
            Monitoring::Paused => SessionState::Paused,
        }
    }

    pub fn accepts_new_session(&self) -> bool {
        matches!(self, SessionState::Idle)
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            SessionState::Recording { .. }
                | SessionState::Transcribing { .. }
                | SessionState::Delivering
        )
    }

    pub fn is_cancellable(&self) -> bool {
        matches!(
            self,
            SessionState::Recording { .. } | SessionState::Transcribing { .. }
        )
    }

    pub fn is_transient_outcome(&self) -> bool {
        matches!(
            self,
            SessionState::NothingHeard | SessionState::Failed(_) | SessionState::Recovery { .. }
        )
    }

    pub fn message(&self) -> Option<String> {
        match self {
            SessionState::NothingHeard => Some("Nothing heard".to_owned()),
            SessionState::Failed(failure) => Some(failure.message()),
            SessionState::Recovery { reason, .. } => Some(reason.clone()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEvent {
    HoldStarted(Language),
    HoldEnded { held_for: Duration },
    Cancelled,
    NotReady(Failure),
    CaptureFailed(Failure),
    Transcribed(Option<String>),
    TranscriptionFailed(String),
    Delivered,
    DeliveryFailed { text: String, reason: String },
    RecoveryDismissed,
    OutcomeExpired,
    MonitoringChanged(Monitoring),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionCommand {
    StartCapture(Language),
    FinishCapture { language: Language },
    DiscardCapture,
    Deliver(String),
    ExpireOutcomeAfter(Duration),
}

#[derive(Clone, Debug)]
pub struct Session {
    state: SessionState,
    monitoring: Monitoring,
}

impl Session {
    pub fn new(monitoring: Monitoring) -> Self {
        Session {
            state: SessionState::resting(monitoring),
            monitoring,
        }
    }

    pub fn state(&self) -> &SessionState {
        &self.state
    }

    pub fn handle(&mut self, event: SessionEvent) -> Vec<SessionCommand> {
        let state = self.state.clone();
        let mut commands = Vec::new();
        let rest = SessionState::resting(self.monitoring);

        match (event, state) {
            (SessionEvent::MonitoringChanged(monitoring), state) => {
                self.monitoring = monitoring;
                match monitoring {
                    Monitoring::Paused => {
                        if state.is_cancellable() {
                            commands.push(SessionCommand::DiscardCapture);
                        }
                        if state != SessionState::Delivering {
                            self.state = SessionState::Paused;
                        }
                    }
                    Monitoring::Active => {
                        if state == SessionState::Paused {
                            self.state = SessionState::Idle;
                        }
                    }
                }
            }
            (SessionEvent::HoldStarted(language), state) => {
                if self.monitoring == Monitoring::Active
                    && (state.accepts_new_session() || state.is_transient_outcome())
                {
                    self.state = SessionState::Recording { language };
                    commands.push(SessionCommand::StartCapture(language));
                }
            }
            (SessionEvent::HoldEnded { held_for }, SessionState::Recording { language }) => {
                if held_for < tuning::MIN_RECORDING {
                    commands.push(SessionCommand::DiscardCapture);
                    self.state = rest;
                } else {
                    self.state = SessionState::Transcribing { language };
                    commands.push(SessionCommand::FinishCapture { language });
                }
            }
            (SessionEvent::Cancelled, state) if state.is_cancellable() => {
                commands.push(SessionCommand::DiscardCapture);
                self.state = rest;
            }
            (SessionEvent::NotReady(failure), state)
                if state.accepts_new_session() || state.is_transient_outcome() =>
            {
                self.fail(failure, &mut commands);
            }
            (SessionEvent::CaptureFailed(failure), SessionState::Recording { .. }) => {
                commands.push(SessionCommand::DiscardCapture);
                self.fail(failure, &mut commands);
            }
            (SessionEvent::Transcribed(Some(text)), SessionState::Transcribing { .. }) => {
                self.state = SessionState::Delivering;
                commands.push(SessionCommand::Deliver(text));
            }
            (SessionEvent::Transcribed(None), SessionState::Transcribing { .. }) => {
                self.state = SessionState::NothingHeard;
                commands.push(SessionCommand::ExpireOutcomeAfter(
                    NOTHING_HEARD_VISIBLE_FOR,
                ));
            }
            (SessionEvent::TranscriptionFailed(detail), SessionState::Transcribing { .. }) => {
                self.fail(Failure::TranscriptionFailed(detail), &mut commands);
            }
            (SessionEvent::Delivered, SessionState::Delivering) => self.state = rest,
            (SessionEvent::DeliveryFailed { text, reason }, SessionState::Delivering) => {
                self.state = SessionState::Recovery { text, reason };
            }
            (SessionEvent::RecoveryDismissed, SessionState::Recovery { .. }) => self.state = rest,
            (
                SessionEvent::OutcomeExpired,
                SessionState::NothingHeard | SessionState::Failed(_),
            ) => self.state = rest,
            _ => {}
        }
        commands
    }

    fn fail(&mut self, failure: Failure, commands: &mut Vec<SessionCommand>) {
        self.state = SessionState::Failed(failure);
        commands.push(SessionCommand::ExpireOutcomeAfter(FAILURE_VISIBLE_FOR));
    }
}
