use gpui::Context;
use ui_kit_gpui::diff_view::Column;

use crate::git::changes::DiffMode;

use super::diff_pane::{FileDiffPane, PaneState};
use super::tree::{Group, Row};
use super::view::{CompareView, Focus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub path: String,
    pub conflict: bool,
    pub status: char,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspected {
    pub subject: String,
    pub files: Vec<String>,
}

impl FileDiffPane {
    pub fn probe_ready(&self) -> bool {
        matches!(self.state, PaneState::Ready)
    }

    pub fn probe_title(&self) -> Option<String> {
        self.title.as_ref().map(|t| t.path.clone())
    }

    pub fn probe_select_new_side(&self, cx: &mut Context<Self>) {
        self.view.update(cx, |v, cx| v.select_side(Column::New, cx));
    }

    pub fn probe_caption(&self) -> Option<String> {
        let title = self.title.as_ref()?;
        title.caption.as_ref().map(|c| c.to_string())
    }
}

impl CompareView {
    pub fn probe_loaded(&self) -> bool {
        self.refs.is_some() && !self.busy()
    }

    pub fn probe_only(&self) -> (usize, usize, usize) {
        let c = self.comparison.ready();
        let n = |f: fn(&crate::git::compare::Comparison) -> usize| c.map_or(0, f);
        (
            n(|c| c.only_a.len()),
            n(|c| c.only_b.len()),
            n(|c| c.equivalent.len()),
        )
    }

    pub fn probe_marked(&self) -> Vec<String> {
        let rows = self.a_rows.iter().chain(&self.b_rows);
        rows.filter(|r| r.equivalent)
            .map(|r| r.commit.subject.clone())
            .collect()
    }

    pub fn probe_subjects(&self, b_side: bool) -> Vec<String> {
        let rows = if b_side { &self.b_rows } else { &self.a_rows };
        rows.iter().map(|r| r.commit.subject.clone()).collect()
    }

    pub fn probe_files(&self) -> Vec<FileRow> {
        self.rows
            .iter()
            .filter_map(|r| match r {
                Row::File {
                    path,
                    conflict,
                    status,
                    ..
                } => Some(FileRow {
                    path: path.clone(),
                    conflict: *conflict,
                    status: *status,
                }),
                _ => None,
            })
            .collect()
    }

    pub fn probe_conflict_paths(&self) -> Vec<String> {
        self.rows
            .iter()
            .filter_map(|r| match r {
                Row::File {
                    group: Group::Conflicts,
                    path,
                    ..
                } => Some(path.clone()),
                _ => None,
            })
            .collect()
    }

    pub fn probe_selected(&self) -> Option<String> {
        self.selected.as_ref().map(|(_, p)| p.clone())
    }

    pub fn probe_cursor_path(&self) -> Option<String> {
        match self.rows.get(self.tree_cursor?)? {
            Row::File { path, .. } => Some(path.clone()),
            _ => None,
        }
    }

    pub fn probe_conflict_bar(&self) -> bool {
        let Some((_, path)) = &self.selected else {
            return false;
        };
        self.inspect.is_none() && self.conflicts().iter().any(|c| c.path == *path)
    }

    pub fn probe_since_fork(&self) -> bool {
        self.mode == DiffMode::SinceMergeBase
    }

    pub fn probe_inspected(&self) -> Option<Inspected> {
        let details = self.inspect.as_ref()?.details.ready()?;
        let subject = details
            .message
            .lines()
            .next()
            .unwrap_or_default()
            .to_string();
        Some(Inspected {
            subject,
            files: details.files.iter().map(|f| f.path.clone()).collect(),
        })
    }

    pub fn probe_inspecting(&self) -> bool {
        self.inspect.is_some()
    }

    pub fn probe_click_commit(&mut self, b_side: bool, index: usize, cx: &mut Context<Self>) {
        self.inspect_commit(if b_side { Focus::B } else { Focus::A }, index, cx);
    }

    pub fn probe_back(&mut self, cx: &mut Context<Self>) {
        self.close_inspect(cx);
    }

    pub fn probe_set_since_fork(&mut self, since: bool, cx: &mut Context<Self>) {
        let mode = if since {
            DiffMode::SinceMergeBase
        } else {
            DiffMode::Now
        };
        self.set_mode(mode, cx);
    }

    pub fn probe_select_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(group) = self.rows.iter().find_map(|r| match r {
            Row::File { group, path: p, .. } if p == path => Some(*group),
            _ => None,
        }) else {
            return;
        };
        self.select(group, path.to_string(), cx);
    }
}
