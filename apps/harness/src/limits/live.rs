use super::{Known, LimitWindow, Limits, Reading};

fn put(windows: &mut Vec<LimitWindow>, live: LimitWindow) {
    match windows.iter_mut().find(|window| window.id == live.id) {
        Some(window) => {
            *window = LimitWindow {
                resets_at: live.resets_at.or(window.resets_at),
                minutes: live.minutes.or(window.minutes),
                ..live
            };
        }
        None => windows.push(live),
    }
}

impl Limits {
    pub(super) fn follow(&mut self, live: Vec<LimitWindow>) {
        if let Self::Windows { windows, .. } = self {
            for window in live {
                put(windows, window);
            }
            windows.sort_by(|one, other| (one.kind, &one.id).cmp(&(other.kind, &other.id)));
        }
    }
}

impl Known {
    pub fn hears(&mut self, live: Vec<LimitWindow>, now: u64) {
        if live.is_empty() {
            return;
        }
        if self.is_checking {
            for window in &live {
                put(&mut self.changed, window.clone());
            }
        }
        let reading = self.reading.get_or_insert_with(|| Reading {
            limits: Limits::Windows {
                plan: None,
                windows: Vec::new(),
            },
            at: now,
        });
        reading.limits.follow(live);
    }
}
