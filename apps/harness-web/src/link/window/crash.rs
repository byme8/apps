use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{Manager, Webview};

use super::Desk;
use crate::desk::{Note, THIRD_CRASH, WindowName};

const TOGETHER: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Crashes(Vec<Instant>);

impl Crashes {
    fn count(&mut self, now: Instant) -> u32 {
        self.0
            .retain(|&then| now.saturating_duration_since(then) < TOGETHER);
        self.0.push(now);
        u32::try_from(self.0.len()).unwrap_or(u32::MAX)
    }
}

pub fn follow(is_stuck: Arc<AtomicBool>) -> impl Fn(&Webview) + Send + Sync + 'static {
    let crashes = Mutex::new(BTreeMap::<WindowName, Crashes>::new());
    move |view| {
        let Some(window) = WindowName::of_label(view.label()) else {
            return;
        };
        let times = crashes.lock().map_or(1, |mut crashes| {
            crashes.entry(window).or_default().count(Instant::now())
        });
        let was_stuck = window == WindowName::Main && is_stuck.swap(false, Ordering::SeqCst);
        let times = if was_stuck { THIRD_CRASH } else { times };
        if let Some(desk) = view.try_state::<Desk>() {
            let _ = desk.send(Note::Crashed { window, times });
        }
        let _ = view.reload();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_crashes_within_half_a_minute_count_together() {
        let mut crashes = Crashes::default();
        let first = Instant::now();
        let after = |seconds| first + Duration::from_secs(seconds);

        assert_eq!(crashes.count(first), 1);
        assert_eq!(crashes.count(after(10)), 2);
        assert_eq!(crashes.count(after(29)), 3);
        assert_eq!(crashes.count(after(31)), 3);
        assert_eq!(crashes.count(after(90)), 1);
    }
}
