use std::sync::Arc;
use std::sync::mpsc::channel;

use super::{App, DeviceAudio, Source};
use crate::audio::Pcm;
use crate::playback::{Engine, Voice};
use crate::project::Track;

impl App {
    pub fn play_position(&self) -> Option<f64> {
        self.engine.as_ref()?.position()
    }

    pub fn playing_track(&self) -> Option<u64> {
        self.play_position().and(self.playing_track)
    }

    pub fn stop_playback(&self) {
        if let Some(engine) = &self.engine {
            engine.stop();
        }
    }

    pub(super) fn engine(&mut self) -> Option<&Engine> {
        if crate::fixture::requested() {
            return None;
        }
        if self.engine.as_ref().is_none_or(Engine::dead) {
            match Engine::open() {
                Ok(engine) => {
                    if self
                        .engine
                        .as_ref()
                        .is_none_or(|old| old.rate != engine.rate)
                    {
                        self.device_audio.clear();
                    }
                    self.engine = Some(engine);
                }
                Err(e) => {
                    self.engine = None;
                    self.status = e;
                }
            }
        }
        self.engine.as_ref()
    }

    pub(super) fn prepare_device_audio(&mut self) {
        let Some(rate) = self.engine.as_ref().map(|e| e.rate) else {
            return;
        };
        for (path, source) in &self.sources {
            let Source::Ready(loaded) = source else {
                continue;
            };
            if self.device_audio.contains_key(path) {
                continue;
            }
            let entry = if loaded.pcm.rate == rate {
                DeviceAudio::Ready(loaded.pcm.clone())
            } else {
                let (tx, rx) = channel();
                let pcm = loaded.pcm.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(Pcm::clone(&pcm).resample(rate).map(Arc::new));
                });
                DeviceAudio::Pending(rx)
            };
            self.device_audio.insert(path.clone(), entry);
        }
        for audio in self.device_audio.values_mut() {
            if let DeviceAudio::Pending(rx) = audio
                && let Ok(result) = rx.try_recv()
            {
                *audio = match result {
                    Ok(pcm) => DeviceAudio::Ready(pcm),
                    Err(e) => DeviceAudio::Failed(e),
                };
            }
        }
    }

    pub(super) fn play(&mut self, from: Option<f64>, only: Option<u64>) {
        let toggles_off = match only {
            Some(id) => from.is_none() && self.playing_track() == Some(id),
            None => self.play_position().is_some() && from.is_none(),
        };
        if toggles_off {
            self.stop_playback();
            return;
        }
        self.playing_track = only;
        let tracks: Vec<Track> = match only {
            Some(id) => self.project.track(id).cloned().into_iter().collect(),
            None => self.project.audible().into_iter().cloned().collect(),
        };
        let end = tracks.iter().map(Track::end).fold(0.0, f64::max);
        let (a, b) = match (from, self.selection, only) {
            (Some(t), _, _) => (t, end),
            (None, Some(range), None) => range,
            (None, _, Some(_)) => {
                let t = &tracks[0];
                if (t.offset..t.end()).contains(&self.cursor) {
                    (self.cursor, end)
                } else {
                    (t.offset, end)
                }
            }
            (None, None, None) if self.cursor < end => (self.cursor, end),
            _ => (0.0, end),
        };
        let Some(rate) = self.engine().map(|e| e.rate) else {
            return;
        };
        let mut voices = Vec::new();
        let mut waiting = Vec::new();
        for track in &tracks {
            match self.device_audio.get(&self.project.resolve(&track.source)) {
                Some(DeviceAudio::Ready(audio)) => {
                    let ratio = rate as f64 / track.rate.max(1) as f64;
                    let scale = |f: u64| (f as f64 * ratio).round() as u64;
                    voices.push(Voice {
                        audio: audio.clone(),
                        spans: track
                            .keep()
                            .iter()
                            .map(|s| (scale(s.start), scale(s.end)))
                            .collect(),
                        offset: (track.offset * rate as f64).round() as i64,
                    });
                }
                Some(DeviceAudio::Failed(e)) => self.status = e.clone(),
                _ => waiting.push(track.name.clone()),
            }
        }
        if !waiting.is_empty() {
            self.status = format!("Still preparing {} for playback.", waiting.join(", "));
        }
        if let Some(engine) = &self.engine {
            engine.play(voices, a, b);
        }
    }
}
