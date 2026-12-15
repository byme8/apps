use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::{Context, Task};

use crate::audio::{AudioSource, InputDevice, input_devices};
use crate::hygiene;
use crate::language::Language;
use crate::platform::{Permission, PermissionState};
use crate::session::coordinator::{Coordinator, blocking};
use crate::session::delivery::{self, DeliveryOutcome};
use crate::session::state::{Failure, SessionEvent};
use crate::transcription::Transcriber;
use crate::tuning;

const LEVEL_INTERVAL: Duration = Duration::from_millis(50);
const LEVEL_STEP: f32 = 0.004;

pub struct ActiveCapture {
    source: AudioSource,
    _meter: Task<()>,
}

pub fn transcribe(
    samples: &[f32],
    language: Language,
    vocabulary: &[String],
    transcriber: &Mutex<Option<Transcriber>>,
) -> Result<Option<String>, String> {
    if !hygiene::has_speech(samples, tuning::SAMPLE_RATE) {
        return Ok(None);
    }
    let mut slot = transcriber
        .lock()
        .map_err(|_| "the transcriber crashed earlier".to_owned())?;
    let transcriber = slot
        .as_mut()
        .ok_or_else(|| Failure::ModelNotReady.message())?;
    let raw = transcriber
        .transcribe(samples, language, vocabulary)
        .map_err(|error| error.to_string())?;
    Ok(hygiene::clean(&raw, language))
}

impl Coordinator {
    pub(super) fn set_devices(&mut self, present: Vec<InputDevice>, cx: &mut Context<Self>) {
        let mut policy = self.settings(cx).devices;
        if !policy.record_seen(&present).is_empty() {
            self.change_settings(cx, |settings| settings.devices = policy.clone());
        }
        let active = policy.resolve(&present).ok();
        self.model.update(cx, |model, cx| {
            if model.devices != present || model.active_device != active {
                model.devices = present;
                model.active_device = active;
                cx.notify();
            }
        });
    }

    pub(super) fn start_capture(&mut self, cx: &mut Context<Self>) {
        self.discard_capture();
        self.expose_focus_of_web_apps_before_delivery();
        if self.permission(Permission::Microphone) == PermissionState::Denied {
            let failure = Failure::PermissionMissing(Permission::Microphone);
            return self.dispatch(SessionEvent::CaptureFailed(failure), cx);
        }
        let present = input_devices();
        let resolved = self.settings(cx).devices.resolve(&present);
        self.set_devices(present, cx);
        let device = match resolved {
            Ok(device) => device,
            Err(reason) => {
                return self.dispatch(
                    SessionEvent::CaptureFailed(Failure::NoInputDevice(reason)),
                    cx,
                );
            }
        };
        let level = Arc::new(AtomicU32::new(0));
        let sink = level.clone();
        let on_level = Box::new(move |value: f32| sink.store(value.to_bits(), Ordering::Relaxed));
        match AudioSource::start(&device, on_level) {
            Ok(source) => {
                let meter = self.spawn_meter(level, self.capture_id, cx);
                self.capture = Some(ActiveCapture {
                    source,
                    _meter: meter,
                });
            }
            Err(error) => self.dispatch(
                SessionEvent::CaptureFailed(Failure::CaptureFailed(error.to_string())),
                cx,
            ),
        }
    }

    fn spawn_meter(&self, level: Arc<AtomicU32>, capture: u64, cx: &mut Context<Self>) -> Task<()> {
        let started = Instant::now();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(LEVEL_INTERVAL).await;
                let value = f32::from_bits(level.load(Ordering::Relaxed));
                let alive = this.update(cx, |this, cx| {
                    if this.capture_id != capture {
                        return false;
                    }
                    if started.elapsed() >= tuning::MAX_RECORDING {
                        this.dispatch(
                            SessionEvent::HoldEnded {
                                held_for: tuning::MAX_RECORDING,
                            },
                            cx,
                        );
                        return false;
                    }
                    this.model.update(cx, |model, cx| {
                        if (model.level - value).abs() >= LEVEL_STEP {
                            model.level = value;
                            cx.notify();
                        }
                    });
                    true
                });
                if !alive.unwrap_or(false) {
                    break;
                }
            }
        })
    }

    pub(super) fn discard_capture(&mut self) {
        self.capture_id += 1;
        if let Some(capture) = self.capture.take() {
            drop(capture.source.stop());
        }
    }

    pub(super) fn finish_capture(&mut self, language: Language, cx: &mut Context<Self>) {
        self.capture_id += 1;
        let capture = self.capture_id;
        let Some(active) = self.capture.take() else {
            let failure = Failure::CaptureFailed("the recording did not start".to_owned());
            return self.dispatch(SessionEvent::TranscriptionFailed(failure.message()), cx);
        };
        let recording = active.source.stop();
        let vocabulary = self.settings(cx).profile(language).vocabulary.clone();
        let transcriber = self.transcriber.clone();
        cx.spawn(async move |this, cx| {
            let started = Instant::now();
            let samples = recording.samples;
            let result =
                blocking(move || transcribe(&samples, language, &vocabulary, &transcriber)).await;
            eprintln!(
                "whisper: transcribed in {:?}: {result:?}",
                started.elapsed()
            );
            let _ = this.update(cx, |this, cx| {
                if this.capture_id != capture {
                    return;
                }
                let event = match result {
                    Some(Ok(text)) => SessionEvent::Transcribed(text),
                    Some(Err(detail)) => SessionEvent::TranscriptionFailed(detail),
                    None => SessionEvent::TranscriptionFailed(
                        "the transcriber stopped unexpectedly".to_owned(),
                    ),
                };
                this.dispatch(event, cx);
            });
        })
        .detach();
    }

    fn expose_focus_of_web_apps_before_delivery(&self) {
        let _ = self.platform.focus.focused_element();
    }

    pub(super) fn deliver_text(&mut self, text: String, cx: &mut Context<Self>) {
        let granted = self.permission(Permission::Accessibility) == PermissionState::Granted;
        match delivery::deliver(
            &text,
            &*self.platform.paster,
            &*self.platform.focus,
            granted,
        ) {
            Ok(pending) => {
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(tuning::CLIPBOARD_RESTORE_DELAY)
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        let outcome = pending.finish(&*this.platform.paster);
                        eprintln!("whisper: delivered: {outcome:?}");
                        this.dispatch(SessionEvent::Delivered, cx);
                    });
                })
                .detach();
            }
            Err(DeliveryOutcome::Blocked { reason } | DeliveryOutcome::Failed { reason }) => {
                eprintln!("whisper: not delivered: {reason}");
                self.dispatch(SessionEvent::DeliveryFailed { text, reason }, cx)
            }
            Err(DeliveryOutcome::Pasted { .. }) => self.dispatch(SessionEvent::Delivered, cx),
        }
    }
}
