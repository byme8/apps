use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{App, Global};
use ui_kit_gpui::appearance_store::stamp;

use super::key_check::KeyIssue;
use super::key_table::known;
use super::keys::bind_all;
use crate::keymap_file::{self, KeymapFile};

const POLL: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, Default)]
pub struct KeymapState {
    pub path: Option<PathBuf>,
    pub file: KeymapFile,
    pub issues: Vec<KeyIssue>,
    pub error: Option<String>,
}

impl Global for KeymapState {}

pub fn state(cx: &App) -> KeymapState {
    cx.try_global::<KeymapState>().cloned().unwrap_or_default()
}

fn apply(file: KeymapFile, error: Option<String>, cx: &mut App) {
    let issues = bind_all(cx, &file);
    let path = keymap_file::path();
    cx.set_global(KeymapState {
        path,
        file,
        issues,
        error,
    });
    cx.refresh_windows();
}

fn reload(path: &Path, cx: &mut App) {
    match keymap_file::load(path) {
        Ok(file) => apply(file, None, cx),
        Err(e) => {
            let last = state(cx).file;
            apply(last, Some(e), cx);
        }
    }
}

pub fn follow(cx: &mut App) {
    let Some(path) = keymap_file::path() else {
        return;
    };
    reload(&path, cx);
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
            seen = now;
            cx.update(|cx| reload(&path, cx));
        }
    })
    .detach();
}

pub const BROKEN: &str =
    "Fix keymap.yaml first; Settings will not overwrite it while it has an error.";

pub fn edit(cx: &mut App, change: impl FnOnce(&mut KeymapFile)) -> Result<(), String> {
    if state(cx).error.is_some() {
        return Err(BROKEN.into());
    }
    let path =
        keymap_file::path().ok_or("Git has no settings folder, so there is no keymap file.")?;
    let mut file = match keymap_file::load(&path) {
        Ok(file) => file,
        Err(e) => {
            let last = state(cx).file;
            apply(last, Some(e), cx);
            return Err(BROKEN.into());
        }
    };
    change(&mut file);
    keymap_file::save(&path, &file, &known())
        .map_err(|e| format!("Keymap file not written: {e}"))?;
    apply(file, None, cx);
    Ok(())
}
