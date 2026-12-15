use std::path::PathBuf;

use gpui::{App, AppContext, Global};

use crate::state_file::Loaded;
use crate::wrap_prefs::{self, Table};

#[derive(Default)]
pub struct WrapPrefs {
    dir: Option<PathBuf>,
    table: Table,
    pub note: Option<String>,
}

impl Global for WrapPrefs {}

pub fn init(dir: Option<PathBuf>, cx: &mut App) {
    cx.set_global(WrapPrefs {
        dir: dir.clone(),
        ..WrapPrefs::default()
    });
    let Some(dir) = dir else {
        return;
    };
    let task = cx.background_spawn(async move { wrap_prefs::load(&dir) });
    cx.spawn(async move |cx| {
        let loaded = task.await;
        cx.update_global::<WrapPrefs, _>(|prefs, _| match loaded {
            Ok(Loaded { value, note }) => {
                for (kind, on) in value {
                    prefs.table.entry(kind).or_insert(on);
                }
                prefs.note = note;
            }
            Err(e) => prefs.note = Some(format!("Wrap settings not read: {e}")),
        });
    })
    .detach();
}

pub fn wraps(path: &str, cx: &App) -> bool {
    let empty = Table::new();
    let table = cx.try_global::<WrapPrefs>().map_or(&empty, |p| &p.table);
    wrap_prefs::wraps(table, path)
}

pub fn remember(path: &str, on: bool, cx: &mut App) {
    let prefs = cx.default_global::<WrapPrefs>();
    prefs.table.insert(wrap_prefs::kind(path), on);
    let (Some(dir), table) = (prefs.dir.clone(), prefs.table.clone()) else {
        return;
    };
    let task = cx.background_spawn(async move { wrap_prefs::save(&dir, &table) });
    cx.spawn(async move |cx| {
        if let Err(e) = task.await {
            cx.update_global::<WrapPrefs, _>(|prefs, _| {
                prefs.note = Some(format!("Wrap setting not saved: {e}"));
            });
        }
    })
    .detach();
}
