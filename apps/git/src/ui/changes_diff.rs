use gpui::Context;

use super::changes::{Group, RowKey};
use super::compare::Source;
use super::shell::Shell;
use crate::git::status::Entry;

fn sources(key: &RowKey, e: &Entry) -> (Source, Source, &'static str) {
    let path = e.path.clone();
    let head = |path: String| Source::Rev {
        rev: "HEAD".into(),
        path,
    };
    match key.group {
        Group::Staged => (
            head(e.old_path.clone().unwrap_or_else(|| path.clone())),
            Source::Index(path),
            "HEAD → index",
        ),
        Group::Changes => (
            Source::Index(path.clone()),
            Source::Work(path),
            "Index → working tree",
        ),
        Group::Untracked => (
            Source::Empty,
            Source::Work(path),
            "Untracked → working tree",
        ),
        Group::Conflicts => (
            head(path.clone()),
            Source::Work(path),
            "HEAD → working tree",
        ),
    }
}

impl Shell {
    pub fn show_change_diff(&mut self, cx: &mut Context<Self>) {
        let Some(diff) = self.changes.diff.clone() else {
            return;
        };
        let current = self.changes.sel.clone().and_then(|k| {
            let e = self.changes.entry(&k)?.clone();
            Some((k, e))
        });
        let reload = std::mem::take(&mut self.changes.reload);
        if current == self.changes.shown && !reload {
            return;
        }
        self.changes.shown = current.clone();
        diff.update(cx, |pane, cx| match current {
            None => pane.clear(cx),
            Some((key, e)) => {
                let (old, new, caption) = sources(&key, &e);
                let renamed = e.old_path.clone().filter(|_| key.group == Group::Staged);
                pane.show_sources(old, new, e.path.clone(), renamed, caption, cx);
            }
        });
    }
}
