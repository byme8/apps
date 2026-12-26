use std::time::{Duration, Instant};

use gpui::{Context, EventEmitter};

use crate::diff_view::DiffView;
use crate::diff_view_goto::{Link, NavMark};
use crate::diff_view_inline::columns;
use crate::diff_view_model::{Diff, DiffMode, Shown, Side};
use crate::diff_view_select::{Column, DiffSelection, TextPoint};

pub const TYPING_RUN: Duration = Duration::from_secs(1);
pub const MAX_UNDO: usize = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffViewEvent {
    Edited,
    Navigate { side: Side, pos: Pos },
}

impl EventEmitter<DiffViewEvent> for DiffView {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub line: u32,
    pub offset: usize,
}

struct Op {
    id: u64,
    at: u32,
    removed: Vec<String>,
    inserted: Vec<String>,
    before: (Pos, Pos),
    after: Pos,
    typing: bool,
    when: Instant,
}

#[derive(Default)]
pub(crate) struct EditState {
    pub on: bool,
    undo: Vec<Op>,
    redo: Vec<Op>,
    next_id: u64,
    saved: u64,
    pub goal: Option<usize>,
    pub new_rows: Vec<u32>,
    pub marked: Option<(u32, std::ops::Range<usize>)>,
    pub link: Option<Link>,
    pub landing: Option<NavMark>,
}

impl EditState {
    fn top(&self) -> u64 {
        self.undo.last().map_or(0, |o| o.id)
    }

    pub fn reset(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.saved = self.top();
        self.goal = None;
        self.link = None;
        self.landing = None;
    }
}

impl DiffView {
    pub fn set_editable(&mut self, on: bool, cx: &mut Context<Self>) {
        self.edit.on = on;
        self.edit.reset();
        if on && self.new.is_empty() {
            self.new.push(String::new());
            self.rediff(cx);
        }
        cx.notify();
    }

    pub fn editable(&self) -> bool {
        self.edit.on
    }

    pub fn is_dirty(&self) -> bool {
        self.edit.on && self.edit.top() != self.edit.saved
    }

    pub fn mark_saved(&mut self, cx: &mut Context<Self>) {
        self.edit.saved = self.edit.top();
        cx.notify();
    }

    pub(crate) fn edit_column(&self) -> Column {
        match self.layout() {
            DiffMode::Unified => Column::Unified,
            DiffMode::SideBySide => Column::New,
        }
    }

    pub(crate) fn line_len(&self, line: u32) -> usize {
        self.new.get(line as usize).map_or(0, String::len)
    }

    pub(crate) fn end_pos(&self) -> Pos {
        let line = self.new.len().saturating_sub(1) as u32;
        Pos {
            line,
            offset: self.line_len(line),
        }
    }

    fn pos_of(&self, p: TextPoint) -> Pos {
        let from = p.row as usize;
        match self.rows.get(from).and_then(|r| r.new) {
            Some(line) => Pos {
                line,
                offset: p.offset.min(self.line_len(line)),
            },
            None => self.rows[from.min(self.rows.len())..]
                .iter()
                .find_map(|r| r.new)
                .map_or_else(|| self.end_pos(), |line| Pos { line, offset: 0 }),
        }
    }

    fn point_of(&self, p: Pos) -> TextPoint {
        let row = self
            .edit
            .new_rows
            .get(p.line as usize)
            .copied()
            .unwrap_or(0);
        TextPoint {
            row,
            offset: p.offset,
        }
    }

    pub(crate) fn cursor(&self) -> Option<(Pos, Pos)> {
        let s = self
            .select
            .selection
            .filter(|s| self.edit.on && s.column == self.edit_column())?;
        Some((self.pos_of(s.anchor), self.pos_of(s.head)))
    }

    pub(crate) fn set_cursor(&mut self, anchor: Pos, head: Pos) {
        let (anchor, head) = (self.point_of(anchor), self.point_of(head));
        if self.hidden(head.row)
            && let Some(Shown::Fold { start, .. }) = self
                .shown
                .get(self.to_shown[head.row as usize] as usize)
                .copied()
        {
            self.expanded.insert(start);
            self.refresh_shown();
        }
        self.select.selection = Some(DiffSelection {
            column: self.edit_column(),
            anchor,
            head,
        });
        self.select.last_column = self.edit_column();
    }

    pub(crate) fn text_between(&self, a: Pos, b: Pos) -> String {
        let (a, b) = (a.min(b), a.max(b));
        if a.line == b.line {
            return self.new[a.line as usize][a.offset..b.offset].to_owned();
        }
        let mut out = self.new[a.line as usize][a.offset..].to_owned();
        for l in a.line + 1..b.line {
            out.push('\n');
            out.push_str(&self.new[l as usize]);
        }
        out.push('\n');
        out.push_str(&self.new[b.line as usize][..b.offset]);
        out
    }

    pub(crate) fn replace(
        &mut self,
        range: (Pos, Pos),
        text: &str,
        typing: bool,
        cx: &mut Context<Self>,
    ) {
        let before = self.cursor().unwrap_or(range);
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let (a, b) = (range.0.min(range.1), range.0.max(range.1));
        let suffix = self.new[b.line as usize][b.offset..].to_owned();
        let joined = format!("{}{text}{suffix}", &self.new[a.line as usize][..a.offset]);
        let inserted: Vec<String> = joined.split('\n').map(str::to_owned).collect();
        let last = inserted.last().map_or(0, String::len);
        let after = Pos {
            line: a.line + inserted.len() as u32 - 1,
            offset: last - suffix.len(),
        };
        let removed = self.splice(a.line, b.line - a.line + 1, inserted.clone());
        let now = Instant::now();
        let saved = self.edit.saved;
        let merge = self.edit.undo.last_mut().filter(|o| {
            typing
                && o.typing
                && o.id != saved
                && o.at == a.line
                && now - o.when < TYPING_RUN
                && o.removed.len() == 1
                && o.inserted.len() == 1
                && inserted.len() == 1
                && removed.len() == 1
        });
        match merge {
            Some(op) => (op.inserted, op.after, op.when) = (inserted, after, now),
            None => {
                self.edit.next_id += 1;
                let id = self.edit.next_id;
                self.edit.undo.push(Op {
                    id,
                    at: a.line,
                    removed,
                    inserted,
                    before,
                    after,
                    typing,
                    when: now,
                });
                if self.edit.undo.len() > MAX_UNDO {
                    self.edit.undo.remove(0);
                }
            }
        }
        self.edit.redo.clear();
        self.finish_edit(after, after, cx);
    }

    fn splice(&mut self, at: u32, count: u32, lines: Vec<String>) -> Vec<String> {
        let range = at as usize..(at + count) as usize;
        if self.new_spans.len() >= range.end {
            self.new_spans
                .splice(range.clone(), std::iter::repeat_n(Vec::new(), lines.len()));
        }
        self.new.splice(range, lines).collect()
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(op) = self.edit.undo.pop() else {
            return false;
        };
        self.splice(op.at, op.inserted.len() as u32, op.removed.clone());
        let (anchor, head) = op.before;
        self.edit.redo.push(op);
        self.finish_edit(anchor, head, cx);
        true
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(op) = self.edit.redo.pop() else {
            return false;
        };
        self.splice(op.at, op.removed.len() as u32, op.inserted.clone());
        let after = op.after;
        self.edit.undo.push(op);
        self.finish_edit(after, after, cx);
        true
    }

    fn finish_edit(&mut self, anchor: Pos, head: Pos, cx: &mut Context<Self>) {
        self.edit.goal = None;
        self.edit.landing = None;
        self.edit.link = None;
        self.rediff(cx);
        self.set_cursor(anchor, head);
        self.reveal_caret();
        cx.emit(DiffViewEvent::Edited);
        cx.notify();
    }

    pub(crate) fn rediff(&mut self, cx: &mut Context<Self>) {
        if self.contents {
            self.old.clone_from(&self.new);
        }
        self.diff = Diff::compute(&self.old, &self.new);
        self.widest = self
            .old
            .iter()
            .chain(&self.new)
            .map(|l| columns(l))
            .max()
            .unwrap_or(0);
        self.intra.clear();
        self.rows = self.diff.rows(self.layout());
        self.refresh_new_rows();
        self.refresh_shown();
        let query = std::mem::take(&mut self.query);
        self.set_query(&query, cx);
    }

    pub(crate) fn refresh_new_rows(&mut self) {
        let mut map = vec![0; self.new.len()];
        for (i, r) in self.rows.iter().enumerate() {
            if let Some(n) = r.new {
                map[n as usize] = i as u32;
            }
        }
        self.edit.new_rows = map;
    }
}
