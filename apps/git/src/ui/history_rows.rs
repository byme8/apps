use gpui::Context;
use ui_kit_gpui::columns::ROW_HEIGHT;

use super::compare::Source;
use super::format;
use super::scroll_keep::ScrollKeep;
use super::shell::Shell;
use super::tabs::{StepFile, TabKey};
use crate::git::history::{Change, History, Kind, Step};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum RowKey {
    Day(String),
    Step(u64),
    File(u64, String),
    Start,
}

#[derive(Clone)]
pub enum HistoryRow {
    Day(String),
    Step {
        id: u64,
        time: String,
        title: String,
        kind: Kind,
        files: usize,
        open: bool,
    },
    File {
        step: u64,
        path: String,
        change: Change,
    },
    Version {
        step: u64,
        time: String,
        title: String,
        path: String,
        change: Change,
    },
    Start(String),
}

impl HistoryRow {
    pub fn key(&self) -> RowKey {
        match self {
            HistoryRow::Day(day) => RowKey::Day(day.clone()),
            HistoryRow::Step { id, .. } => RowKey::Step(*id),
            HistoryRow::File { step, path, .. } | HistoryRow::Version { step, path, .. } => {
                RowKey::File(*step, path.clone())
            }
            HistoryRow::Start(_) => RowKey::Start,
        }
    }
}

fn step_row(step: &Step, open: bool) -> HistoryRow {
    HistoryRow::Step {
        id: step.id,
        time: format::time_of_day(step.time),
        title: step.title(),
        kind: step.kind,
        files: step.changes.len(),
        open,
    }
}

fn version_row(step: &Step, path: &str) -> Option<HistoryRow> {
    let change = step.changes.iter().find(|c| c.path == path)?.change();
    let edited = match change {
        Change::Added => "Added",
        Change::Modified => "Edited",
        Change::Deleted => "Deleted",
    };
    Some(HistoryRow::Version {
        step: step.id,
        time: format::time_of_day(step.time),
        title: if step.label.is_empty() {
            edited.into()
        } else {
            step.label.clone()
        },
        path: path.to_string(),
        change,
    })
}

fn rows_of(
    history: &History,
    today: String,
    filter: Option<&str>,
    open: impl Fn(u64) -> bool,
) -> Vec<HistoryRow> {
    let mut rows = Vec::new();
    let mut day = today;
    let mut dated = |rows: &mut Vec<HistoryRow>, time: i64| {
        let of = format::day(time);
        if of != day {
            rows.push(HistoryRow::Day(of.clone()));
            day = of;
        }
    };
    if let Some(path) = filter {
        for step in history.steps.iter().rev() {
            if let Some(row) = version_row(step, path) {
                dated(&mut rows, step.time);
                rows.push(row);
            }
        }
        return rows;
    }
    for step in history.steps.iter().rev() {
        dated(&mut rows, step.time);
        let open = open(step.id);
        rows.push(step_row(step, open));
        if open {
            rows.extend(step.changes.iter().map(|c| HistoryRow::File {
                step: step.id,
                path: c.path.clone(),
                change: c.change(),
            }));
        }
    }
    dated(&mut rows, history.start);
    rows.push(HistoryRow::Start(format::time_of_day(history.start)));
    rows
}

impl Shell {
    pub fn rebuild_history(&mut self, cx: &mut Context<Self>) {
        let rows = self.open_history().map_or_else(Vec::new, |h| {
            let today = format::day(super::history::now());
            let filter = self.history.filter.as_deref();
            rows_of(h, today, filter, |id| self.history.open.contains(&id))
        });
        let h = &mut self.history;
        let keep = ScrollKeep::of(&h.list, |i| h.rows.get(i).map(HistoryRow::key));
        h.rows = rows;
        keep.restore(&h.list, h.rows.iter().map(HistoryRow::key));
        self.launch_history(cx);
        cx.notify();
    }

    pub fn history_at(&self) -> Option<usize> {
        let sel = self.history.sel.as_ref()?;
        self.history.rows.iter().position(|r| r.key() == *sel)
    }

    pub fn select_history(&mut self, key: RowKey, cx: &mut Context<Self>) {
        self.history.sel = Some(key.clone());
        if let Some(i) = self.history_at() {
            self.history.list.scroll_to_reveal_item(i);
        }
        if let RowKey::File(step, path) = &key
            && let Some(file) = self.step_file(*step, path)
        {
            self.open_tab(TabKey::Step(file), true, cx);
        }
        cx.notify();
    }

    fn step_file(&self, step: u64, path: &str) -> Option<StepFile> {
        let found = self.open_history()?.step(step)?;
        let change = found.changes.iter().find(|c| c.path == path)?;
        Some(StepFile {
            step,
            time: format::time_of_day(found.time),
            path: path.to_string(),
            old: Source::of_content(&change.before),
            new: Source::of_content(&change.after),
        })
    }

    pub fn reveal_step(&mut self, step: u64, path: &str) {
        let key = RowKey::File(step, path.to_string());
        if self.history.sel.as_ref() != Some(&key) {
            self.history.sel = Some(key);
            if let Some(i) = self.history_at() {
                self.history.list.scroll_to_reveal_item(i);
            }
        }
    }

    pub fn set_step_open(&mut self, id: u64, open: bool, cx: &mut Context<Self>) {
        if open {
            self.history.open.insert(id);
        } else {
            self.history.open.remove(&id);
        }
        self.rebuild_history(cx);
    }

    pub fn history_page(&self) -> isize {
        let height = f32::from(self.history.list.viewport_bounds().size.height);
        ((height / ROW_HEIGHT).floor() as isize).max(1)
    }

    pub fn history_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(last) = self.history.rows.len().checked_sub(1) else {
            return;
        };
        let last = last as isize;
        let mut at = match self.history_at() {
            Some(i) => (i as isize).saturating_add(delta).clamp(0, last),
            None => 0,
        };
        if matches!(self.history.rows[at as usize], HistoryRow::Day(_)) {
            at += if delta < 0 && at > 0 { -1 } else { 1 };
        }
        self.select_history(self.history.rows[at as usize].key(), cx);
    }

    pub fn open_history_row(&mut self, open: Option<bool>, cx: &mut Context<Self>) {
        let Some(row) = self.history_at().map(|i| self.history.rows[i].clone()) else {
            return;
        };
        match (row, open) {
            (HistoryRow::Step { id, files, .. }, Some(want)) if files > 0 => {
                self.set_step_open(id, want, cx)
            }
            (
                HistoryRow::Step {
                    id, files, open, ..
                },
                None,
            ) if files > 0 => self.set_step_open(id, !open, cx),
            (HistoryRow::File { step, .. }, Some(false)) => {
                self.select_history(RowKey::Step(step), cx)
            }
            (
                HistoryRow::File { step, path, .. } | HistoryRow::Version { step, path, .. },
                None,
            ) => self.keep_step_file(step, &path, cx),
            _ => {}
        }
    }

    pub fn keep_step_file(&mut self, step: u64, path: &str, cx: &mut Context<Self>) {
        if let Some(file) = self.step_file(step, path) {
            self.open_tab(TabKey::Step(file), false, cx);
        }
    }
}
