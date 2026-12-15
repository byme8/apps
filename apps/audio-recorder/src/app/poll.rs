use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use gpui::Window;

use super::{App, DeviceAudio, Loaded, Source};
use crate::audio;
use crate::devices;
use crate::ui_record::phase;

pub(super) fn decode(path: &Path) -> Result<Loaded, String> {
    audio::decode_file(path).map(|pcm| Loaded {
        peaks: audio::peaks(&pcm),
        pcm: Arc::new(pcm),
    })
}

fn drain<T>(receivers: &mut Vec<Receiver<T>>) -> Vec<T> {
    let mut done = Vec::new();
    receivers.retain(|rx| match rx.try_recv() {
        Ok(v) => {
            done.push(v);
            false
        }
        Err(e) => e == TryRecvError::Empty,
    });
    done
}

impl App {
    pub(super) fn ready_sources(&self) -> HashMap<PathBuf, Arc<Loaded>> {
        self.sources
            .iter()
            .filter_map(|(p, s)| match s {
                Source::Ready(l) => Some((p.clone(), l.clone())),
                _ => None,
            })
            .collect()
    }

    pub fn busy(&self) -> bool {
        self.recording.is_some()
            || self.play_position().is_some()
            || self.phase.moving
            || self
                .device_audio
                .values()
                .any(|a| matches!(a, DeviceAudio::Pending(_)))
            || !self.imports.is_empty()
            || !self.exports.is_empty()
            || self
                .sources
                .values()
                .any(|s| matches!(s, Source::Loading(_)))
    }

    pub fn poll(&mut self, now: f64, window: &mut Window) {
        if now - self.mics_at > 2.0 && self.recording.is_none() {
            self.mics_at = now;
            self.mics = devices::inputs();
            if self.settings.learn(&self.mics) {
                let _ = self.settings.save();
            }
        }
        let wanted: Vec<PathBuf> = self
            .project
            .tracks
            .iter()
            .map(|t| self.project.resolve(&t.source))
            .collect();
        for path in wanted {
            self.sources.entry(path.clone()).or_insert_with(|| {
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let _ = tx.send(decode(&path));
                });
                Source::Loading(rx)
            });
        }
        for source in self.sources.values_mut() {
            if let Source::Loading(rx) = source
                && let Ok(result) = rx.try_recv()
            {
                *source = match result {
                    Ok(loaded) => Source::Ready(Arc::new(loaded)),
                    Err(e) => Source::Failed(e),
                };
            }
        }
        for (path, result) in drain(&mut self.imports) {
            self.finish_import(path, result);
        }
        for result in drain(&mut self.exports) {
            self.status = match result {
                Ok(path) => format!("Exported {}", path.display()),
                Err(e) => e,
            };
        }
        self.prepare_device_audio();
        if let Some(rec) = &mut self.recording {
            self.log.append(&mut rec.live.log.lock().unwrap());
            if let Some(parts) = rec.finished() {
                self.recording = None;
                self.finish_recording(parts);
                if self.quit_after_recording {
                    window.remove_window();
                }
            }
        }
        self.advance_phase(now);
    }

    pub fn advance_phase(&mut self, now: f64) {
        let recording = self.recording.is_some();
        if recording != self.phase_recording {
            self.phase_recording = recording;
            self.phase_since = now;
        }
        self.phase = phase(recording, now - self.phase_since);
    }
}
