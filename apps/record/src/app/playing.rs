use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::channel;

use super::render_cache::Sound;
use super::{App, DeviceAudio, Source};
use crate::audio::Pcm;
use crate::playback::Engine;
use crate::playback_voice::Voice;
use crate::project::Track;

fn voice(track: &Track, rate: u32, audio: Option<Arc<Pcm>>) -> Voice {
    let ratio = rate as f64 / track.rate.max(1) as f64;
    let scale = |f: u64| (f as f64 * ratio).round() as u64;
    Voice {
        track: track.id,
        audio,
        spans: track
            .keep()
            .iter()
            .map(|s| (scale(s.start), scale(s.end)))
            .collect(),
        offset: (track.offset * rate as f64).round() as i64,
        takeover: None,
    }
}

impl App {
    pub(super) fn divide_playing(&mut self, first: u64, second: u64) {
        let Some(engine) = self.engine.as_ref().filter(|e| e.position().is_some()) else {
            return;
        };
        let Some((_, heard)) = self.playing.iter().find(|(id, _)| *id == first) else {
            return;
        };
        let heard = heard.clone();
        let half = |id| Some(voice(self.project.track(id)?, engine.rate, None));
        if let (Some(a), Some(b)) = (half(first), half(second)) {
            engine.divide(first, [a, b]);
            self.playing.push((second, heard));
        }
    }

    pub(super) fn plays(&self, id: u64) -> bool {
        self.play_position().is_some() && self.playing.iter().any(|(track, _)| *track == id)
    }

    pub(super) fn refresh_playback(&mut self) {
        let Some(engine) = self.engine.as_ref().filter(|e| e.position().is_some()) else {
            return;
        };
        let mut playing = std::mem::take(&mut self.playing);
        for (id, heard) in &mut playing {
            let sound = self.project.track(*id).and_then(|t| self.sound(t));
            let Some(sound) = sound.filter(|s| heard.as_ref() != Some(s)) else {
                continue;
            };
            if let Some(DeviceAudio::Ready(audio)) = self.device_audio.get(&sound) {
                engine.replace(*id, audio.clone());
                *heard = Some(sound);
            }
        }
        self.playing = playing;
    }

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
        let mut needed: HashMap<Sound, Arc<Pcm>> = self
            .renders
            .ready()
            .map(|(id, loaded)| (Sound::Render(id), loaded.pcm.clone()))
            .collect();
        for track in &self.project.tracks {
            let path = self.project.resolve(&track.source);
            if let Some(Source::Ready(loaded)) = self.sources.get(&path) {
                needed.insert(Sound::Source(path), loaded.pcm.clone());
            }
        }
        self.device_audio
            .retain(|sound, _| needed.contains_key(sound));
        for (sound, pcm) in needed {
            self.device_audio.entry(sound).or_insert_with(|| {
                if pcm.rate == rate {
                    return DeviceAudio::Ready(pcm);
                }
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let _ = tx.send(Pcm::clone(&pcm).resample(rate).map(Arc::new));
                });
                DeviceAudio::Pending(rx)
            });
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
        self.playing.clear();
        for track in &tracks {
            let sound = self.sound(track);
            let audio = match sound.as_ref().and_then(|s| self.device_audio.get(s)) {
                Some(DeviceAudio::Ready(audio)) => Some(audio.clone()),
                Some(DeviceAudio::Failed(e)) => {
                    self.status = e.clone();
                    None
                }
                _ => {
                    waiting.push(track.name.clone());
                    None
                }
            };
            self.playing
                .push((track.id, sound.filter(|_| audio.is_some())));
            voices.push(voice(track, rate, audio));
        }
        if !waiting.is_empty() {
            self.status = format!("Still preparing {} for playback.", waiting.join(", "));
        }
        if let Some(engine) = &self.engine {
            engine.play(voices, a, b);
        }
    }
}
