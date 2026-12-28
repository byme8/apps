use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use app_base::appearance::{
    OVERRIDE_VAR, capture_override, default_path, load, parse, parse_override, save, stamp, word,
    write_atomic,
};
use gpui::{App, Task};

use crate::theme::{self, Appearance};

const POLL: Duration = Duration::from_secs(1);

pub fn follow_saved(cx: &mut App) {
    if let Some(appearance) = capture_override() {
        apply(appearance, cx);
    } else if let Some(path) = default_path() {
        apply_saved(&path, cx);
        watch(path, cx).detach();
    }
}

pub fn apply(appearance: Appearance, cx: &mut App) {
    theme::set_appearance(appearance, cx);
}

pub fn choose(appearance: Appearance, cx: &mut App) -> io::Result<()> {
    let saved = match default_path() {
        Some(path) if capture_override().is_none() => save(&path, appearance),
        _ => Ok(()),
    };
    apply(appearance, cx);
    saved
}

pub fn apply_saved(path: &Path, cx: &mut App) -> Appearance {
    if let Ok(appearance) = load(path) {
        apply(appearance, cx);
    }
    theme::appearance()
}

pub fn watch(path: PathBuf, cx: &mut App) -> Task<()> {
    let mut seen = stamp(&path).ok().flatten();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(POLL).await;
            let Ok(now) = stamp(&path) else {
                continue;
            };
            if now == seen {
                continue;
            }
            let Ok(appearance) = load(&path) else {
                continue;
            };
            seen = now;
            if appearance != theme::appearance() {
                cx.update(|cx| apply(appearance, cx));
            }
        }
    })
}
