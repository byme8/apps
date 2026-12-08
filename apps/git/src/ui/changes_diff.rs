use gpui::{Context, Entity};

use super::changes::{Group, RowKey};
use super::compare::{FileDiffPane, PaneEvent, Source};
use super::shell::Shell;
use crate::git::status::Entry;

pub(super) fn sources(key: &RowKey, e: &Entry) -> (Source, Source, &'static str) {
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
    pub(super) fn set_entries(&mut self, entries: Vec<Entry>) {
        let groups = self.shown_groups();
        self.changes.entries = entries;
        self.changes.loaded = true;
        self.changes.rebuild();
        self.changes.reload |= self.shown_groups() != groups;
    }

    fn shown_groups(&self) -> Vec<Group> {
        let Some((shown, _)) = &self.changes.shown else {
            return Vec::new();
        };
        let keys = self.changes.keys();
        keys.into_iter()
            .filter(|k| k.path == shown.path)
            .map(|k| k.group)
            .collect()
    }

    pub(super) fn follow_edit_unstaged(
        &self,
        pane: Entity<FileDiffPane>,
        cx: &mut Context<Self>,
    ) -> Entity<FileDiffPane> {
        cx.subscribe(&pane, |shell, pane, e: &PaneEvent, cx| {
            let PaneEvent::EditUnstaged(path) = e else {
                return;
            };
            let key = RowKey {
                group: Group::Changes,
                path: path.clone(),
            };
            shell.changes.sel = Some(key);
            shell.changes.shown = None;
            let (old, new) = (Source::Index(path.clone()), Source::Work(path.clone()));
            pane.update(cx, |p, cx| {
                p.show_sources(old, new, path.clone(), None, "Index → working tree", cx);
            });
            shell.refresh(cx);
        })
        .detach();
        pane
    }

    pub fn select_change(&mut self, key: RowKey, cx: &mut Context<Self>) {
        if let Some(i) = self.changes.row_of(&key) {
            self.changes.list.scroll_to_reveal_item(i);
        }
        if std::mem::take(&mut self.changes.held) {
            self.changes.shown = None;
        }
        self.changes.sel = Some(key);
        self.show_change_diff(cx);
        cx.notify();
    }

    pub fn show_change_diff(&mut self, cx: &mut Context<Self>) {
        let Some(diff) = self.changes.diff.clone() else {
            return;
        };
        let current = self.changes.sel.clone().and_then(|k| {
            let e = self.changes.entry(&k)?.clone();
            Some((k, e))
        });
        let reload = std::mem::take(&mut self.changes.reload);
        if current == self.changes.shown {
            if reload {
                diff.update(cx, |pane, cx| pane.reload(cx));
            }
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
