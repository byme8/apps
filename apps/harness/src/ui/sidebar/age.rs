use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{Context, SharedString, Task};

use super::Sidebar;

const MINUTE: u64 = 60 * 1000;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

pub(super) fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_millis() as u64)
}

pub(super) fn age(used: u64, now: u64) -> Option<SharedString> {
    if used == 0 {
        return None;
    }
    let past = now.saturating_sub(used);
    Some(match past {
        0..MINUTE => "now".into(),
        MINUTE..HOUR => format!("{}m", past / MINUTE).into(),
        HOUR..DAY => format!("{}h", past / HOUR).into(),
        _ => format!("{}d", past / DAY).into(),
    })
}

pub(super) fn redraw_each_minute(cx: &mut Context<Sidebar>) -> Task<()> {
    cx.spawn(async move |sidebar, cx| {
        loop {
            let minute = Duration::from_millis(MINUTE);
            cx.background_executor().timer(minute).await;
            if sidebar.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        }
    })
}
