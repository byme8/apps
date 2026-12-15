use gpui::{Context, Window};

use crate::item::AudioDevice;
use crate::launch::Outcome;
use crate::launcher::{Entry, Launcher};
use crate::matching::{self, Score};

const NAMES: [&str; 2] = ["Bluetooth", "Bluetooth audio"];

pub fn action(device: &AudioDevice) -> &'static str {
    if device.connected {
        "Disconnect"
    } else {
        "Connect"
    }
}

impl Launcher {
    pub fn scan_audio(&mut self, cx: &mut Context<Self>) {
        if crate::fixture::active() {
            return;
        }
        let devices = crate::bt_audio::list();
        cx.spawn(async move |this, cx| {
            let Ok(audio) = devices.recv_async().await else {
                return;
            };
            this.update(cx, |l, cx| {
                if l.audio != audio {
                    l.audio = audio;
                    l.refresh(true, cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn audio_entries(&self, query: &str) -> Vec<(Entry, Score)> {
        if query.trim().is_empty() {
            return Vec::new();
        }
        self.audio
            .iter()
            .filter_map(|device| {
                let names: Vec<&str> = std::iter::once(device.name.as_str()).chain(NAMES).collect();
                matching::best_of(query, &names)
                    .filter(|&s| s >= Score::WordStart)
                    .map(|s| (Entry::Audio(device.clone()), s))
            })
            .collect()
    }

    pub fn run_audio(&mut self, device: AudioDevice, window: &mut Window, cx: &mut Context<Self>) {
        let outcome = crate::bt_audio::toggle(&device);
        self.hide(window);
        cx.spawn_in(window, async move |this, cx| {
            let result = outcome
                .recv_async()
                .await
                .unwrap_or_else(|_| Outcome::Failed("the Bluetooth thread stopped".into()));
            if let Outcome::Failed(e) = result {
                let verb = action(&device).to_lowercase();
                this.update(cx, |l, _| {
                    l.pending = Some(format!("Could not {verb} {}: {e}", device.name));
                })
                .ok();
            }
        })
        .detach();
    }
}
