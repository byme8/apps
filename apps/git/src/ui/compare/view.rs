use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

use gpui::{AppContext, Axis, Context, Entity, ListAlignment, ListState, Task, Window, px};
use ui_kit_gpui::split::SplitState;

use crate::git::changes::DiffMode as ChangeMode;
use crate::git::compare::Comparison;
use crate::git::merge::{BlobRef, Conflict, MergePrediction};

use super::diff_load::Source;
use super::diff_pane::{FileDiffPane, Title};
use super::inspect::Inspect;
use super::load::{Changes, CommitRow, Slot};
use super::search::Search;
use super::short_ref;
use super::tree::{self, Group, Row};

const OVERDRAW: f32 = 200.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ConflictSide {
    Ours,
    Theirs,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Focus {
    A,
    B,
    Found,
    Files,
    CommitFiles,
}

pub(super) struct Splits {
    pub top: SplitState,
    pub commits: SplitState,
    pub bottom: SplitState,
}

pub struct CompareView {
    pub repo: PathBuf,
    pub(super) refs: Option<(String, String)>,
    pub(super) mode: ChangeMode,
    pub(super) forkless: bool,
    pub(super) comparison: Slot<Comparison>,
    pub(super) prediction: Slot<MergePrediction>,
    pub(super) files: Slot<Changes>,
    pub(super) a_rows: Vec<CommitRow>,
    pub(super) b_rows: Vec<CommitRow>,
    pub(super) a_list: ListState,
    pub(super) b_list: ListState,
    pub(super) collapsed: HashSet<String>,
    pub(super) rows: Vec<Row>,
    pub(super) file_list: ListState,
    pub(super) selected: Option<(Group, String)>,
    pub(super) tree_cursor: Option<usize>,
    pub(super) focus: Focus,
    pub(super) inspect: Option<Inspect>,
    pub(super) conflict_side: ConflictSide,
    pub(super) diff: Entity<FileDiffPane>,
    pub(super) search: Search,
    pub(super) splits: Splits,
    pub(super) generation: u64,
    pub(super) files_generation: u64,
    pub(super) tasks: Vec<Task<()>>,
    pub(super) files_task: Option<Task<()>>,
    pub(super) started: Instant,
}

pub(super) fn list_state() -> ListState {
    ListState::new(0, ListAlignment::Top, px(OVERDRAW))
}

impl CompareView {
    pub fn new(repo: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let diff = cx.new(|cx| FileDiffPane::new(repo.clone(), window, cx));
        let search = Search::new(window, cx);
        Self {
            repo,
            refs: None,
            mode: ChangeMode::SinceMergeBase,
            forkless: false,
            comparison: Slot::Loading,
            prediction: Slot::Loading,
            files: Slot::Loading,
            a_rows: Vec::new(),
            b_rows: Vec::new(),
            a_list: list_state(),
            b_list: list_state(),
            collapsed: HashSet::new(),
            rows: Vec::new(),
            file_list: list_state(),
            selected: None,
            tree_cursor: None,
            focus: Focus::Files,
            inspect: None,
            conflict_side: ConflictSide::Ours,
            diff,
            search,
            splits: Splits {
                top: SplitState::ratio(Axis::Vertical, 0.34, 120.0, 200.0),
                commits: SplitState::ratio(Axis::Horizontal, 0.5, 200.0, 200.0),
                bottom: SplitState::fixed(Axis::Horizontal, 380.0, 220.0, 360.0),
            },
            generation: 0,
            files_generation: 0,
            tasks: Vec::new(),
            files_task: None,
            started: Instant::now(),
        }
    }

    pub fn set_refs(&mut self, a: String, b: String, cx: &mut Context<Self>) {
        if self.refs.as_ref() == Some(&(a.clone(), b.clone())) {
            return;
        }
        self.refs = Some((a, b));
        self.selected = None;
        self.tree_cursor = None;
        self.inspect = None;
        self.diff.update(cx, |d, cx| d.clear(cx));
        self.refresh(cx);
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.refs.is_none() {
            return;
        }
        if self.forkless {
            self.forkless = false;
            self.mode = ChangeMode::SinceMergeBase;
        }
        self.reload(cx);
        self.restart_search(cx);
        self.reload_inspect(cx);
        cx.notify();
    }

    pub(super) fn set_mode(&mut self, mode: ChangeMode, cx: &mut Context<Self>) {
        if mode != self.mode {
            self.mode = mode;
            self.reload_files(cx);
            cx.notify();
        }
    }

    pub(super) fn short_refs(&self) -> Option<(String, String)> {
        let (a, b) = self.refs.as_ref()?;
        Some((short_ref(a).to_string(), short_ref(b).to_string()))
    }

    pub(super) fn sync_commit_lists(&mut self) {
        self.a_list.reset(self.a_rows.len());
        self.b_list.reset(self.b_rows.len());
    }

    pub(super) fn conflicts(&self) -> &[Conflict] {
        self.prediction
            .ready()
            .map_or(&[], |p| p.conflicts.as_slice())
    }

    pub(super) fn rebuild_rows(&mut self) {
        let files = self.files.ready().map(|c| c.files.as_slice());
        self.rows = tree::rows(files, self.conflicts(), &self.collapsed);
        self.file_list.reset(self.rows.len());
        self.tree_cursor = self
            .tree_cursor
            .map(|i| i.min(self.rows.len().saturating_sub(1)));
    }

    pub(super) fn toggle(&mut self, key: String, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        self.rebuild_rows();
        cx.notify();
    }

    pub(super) fn select(&mut self, group: Group, path: String, cx: &mut Context<Self>) {
        self.focus = Focus::Files;
        self.tree_cursor = self.rows.iter().position(
            |r| matches!(r, Row::File { group: g, path: p, .. } if *g == group && *p == path),
        );
        self.selected = Some((group, path));
        self.refresh_selection(cx);
        cx.notify();
    }

    pub(super) fn set_conflict_side(&mut self, side: ConflictSide, cx: &mut Context<Self>) {
        self.conflict_side = side;
        self.refresh_selection(cx);
        cx.notify();
    }

    pub(super) fn refresh_selection(&mut self, cx: &mut Context<Self>) {
        if self.inspect.is_some() {
            self.show_inspected_file(cx);
            return;
        }
        let (Some((_, path)), Some((a, b))) = (self.selected.clone(), self.refs.clone()) else {
            return;
        };
        let conflict = self.conflicts().iter().find(|c| c.path == path).cloned();
        if let Some(c) = conflict
            .as_ref()
            .filter(|c| c.ours.is_some() || c.theirs.is_some())
        {
            let blob = |r: &Option<BlobRef>| {
                r.as_ref()
                    .map_or(Source::Empty, |r| Source::Blob(r.id.clone()))
            };
            let (sa, sb) = self.short_refs().unwrap_or_default();
            let (theirs, label) = match self.conflict_side {
                ConflictSide::Ours => (blob(&c.ours), format!("base \u{2192} {sa}")),
                ConflictSide::Theirs => (blob(&c.theirs), format!("base \u{2192} {sb}")),
            };
            let title = Title {
                path,
                old_path: None,
                caption: Some(label.into()),
            };
            self.diff
                .update(cx, |d, cx| d.load(blob(&c.base), theirs, title, cx));
            return;
        }
        let Some(changes) = self.files.ready() else {
            return;
        };
        let Some(change) = changes.files.iter().find(|f| f.path == path) else {
            if let Some(c) = conflict {
                let title = Title {
                    path,
                    old_path: None,
                    caption: Some("would conflict".into()),
                };
                self.diff
                    .update(cx, |d, cx| d.note(title, c.message.trim().to_string(), cx));
            }
            return;
        };
        let old_rev = match self.mode {
            ChangeMode::SinceMergeBase => changes.base.clone().unwrap_or(a),
            ChangeMode::Now => a,
        };
        let old_rev = (change.status != 'A').then_some(old_rev);
        let (path, old_path) = (change.path.clone(), change.old_path.clone());
        self.diff
            .update(cx, |d, cx| d.show(old_rev, b, path, old_path, cx));
    }
}
