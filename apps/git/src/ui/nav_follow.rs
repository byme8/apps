use std::path::Path;

use gpui::{Context, Entity};

use super::changes::{Group, LeftMode, RowKey};
use super::changes_diff::sources;
use super::compare::{FileDiffPane, PaneEvent, Source};
use super::shell::Shell;
use crate::git::status::Entry;

const GROUPS: [Group; 4] = [
    Group::Changes,
    Group::Untracked,
    Group::Conflicts,
    Group::Staged,
];

fn repo_path(source: &Source) -> Option<&str> {
    let path = match source {
        Source::Work(p) | Source::Index(p) | Source::Rev { path: p, .. } => p,
        Source::Empty | Source::Blob(_) => return None,
    };
    (!Path::new(path).is_absolute()).then_some(path.as_str())
}

impl Shell {
    pub(super) fn follow_navigation(
        &self,
        pane: Entity<FileDiffPane>,
        mode: LeftMode,
        cx: &mut Context<Self>,
    ) -> Entity<FileDiffPane> {
        cx.subscribe(&pane, move |shell, _, e: &PaneEvent, cx| {
            let PaneEvent::Navigated { old, new } = e else {
                return;
            };
            match mode {
                LeftMode::Files => shell.follow_file(repo_path(new).map(str::to_owned), cx),
                _ => shell.follow_change(old, new, cx),
            }
        })
        .detach();
        pane
    }

    fn follow_change(&mut self, old: &Source, new: &Source, cx: &mut Context<Self>) {
        let path = repo_path(new).map(str::to_owned);
        let rows: Vec<_> = path
            .into_iter()
            .flat_map(|path| {
                GROUPS.map(|group| RowKey {
                    group,
                    path: path.clone(),
                })
            })
            .filter_map(|key| Some((key.clone(), self.changes.entry(&key)?.clone())))
            .collect();
        let same = |(key, e): &&(RowKey, Entry)| {
            let (o, n, _) = sources(key, e);
            o == *old && n == *new
        };
        let exact = rows.iter().find(same);
        self.changes.held = exact.is_none();
        let shown = exact.or(rows.first()).cloned();
        self.changes.sel = shown.as_ref().map(|(k, _)| k.clone());
        self.changes.shown = shown;
        if let Some(i) = self
            .changes
            .sel
            .as_ref()
            .and_then(|k| self.changes.row_of(k))
        {
            self.changes.list.scroll_to_reveal_item(i);
        }
        cx.notify();
    }

    fn follow_file(&mut self, rel: Option<String>, cx: &mut Context<Self>) {
        self.files.sel = rel.clone();
        self.files.reveal = rel.clone();
        let Some(rel) = rel else {
            return cx.notify();
        };
        let mut dir = String::new();
        let mut ignored = false;
        let parents: Vec<&str> = rel.split('/').collect();
        for part in &parents[..parents.len().saturating_sub(1)] {
            dir = if dir.is_empty() {
                (*part).to_owned()
            } else {
                format!("{dir}/{part}")
            };
            ignored = ignored
                || self
                    .files
                    .dirs
                    .values()
                    .flatten()
                    .any(|e| e.rel == dir && e.ignored);
            self.files.open.insert(dir.clone());
            if !self.files.dirs.contains_key(&dir) {
                self.load_dir(dir.clone(), ignored, cx);
            }
        }
        self.files.rebuild();
        self.files.reveal_pending();
        cx.notify();
    }
}
