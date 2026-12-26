use std::ops::{Range, RangeInclusive};

use gpui::{
    App, ClipboardItem, Context, FocusHandle, Focusable, KeyBinding, Pixels, Point, actions,
};

use crate::diff_view::DiffView;
use crate::diff_view_model::{DiffMode, NONE, Shown, Side};
use crate::text_field_word::word_at;

actions!(
    ui_kit_diff_view,
    [CopySelection, SelectSide, ClearSelection]
);

pub const DIFF_CONTEXT: &str = "KitDiffView";

pub type LineOffset = (u32, usize);

// BUG: `secondary-` panics in `KeyBinding::new` at the pinned gpui rev, so the modifier is chosen explicitly.
pub fn bind_keys(cx: &mut App) {
    let (copy, all) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-a")
    } else {
        ("ctrl-c", "ctrl-a")
    };
    cx.bind_keys([
        KeyBinding::new(copy, CopySelection, Some(DIFF_CONTEXT)),
        KeyBinding::new(all, SelectSide, Some(DIFF_CONTEXT)),
        KeyBinding::new("escape", ClearSelection, Some(DIFF_CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Old,
    New,
    Unified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextPoint {
    pub row: u32,
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiffSelection {
    pub column: Column,
    pub anchor: TextPoint,
    pub head: TextPoint,
}

impl DiffSelection {
    pub fn ordered(&self) -> (TextPoint, TextPoint) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    pub fn rows(&self) -> RangeInclusive<u32> {
        let (from, to) = self.ordered();
        let ends_before = to.offset == 0 && to.row > from.row;
        from.row..=to.row - u32::from(ends_before)
    }
}

pub(crate) struct SelectState {
    pub focus: FocusHandle,
    pub selection: Option<DiffSelection>,
    pub dragging: bool,
    pub released: Option<Point<Pixels>>,
    pub gutter: f32,
    pub last_column: Column,
}

impl SelectState {
    pub fn new(cx: &mut Context<DiffView>) -> Self {
        Self {
            focus: cx.focus_handle(),
            selection: None,
            dragging: false,
            released: None,
            gutter: 0.0,
            last_column: Column::New,
        }
    }
}

impl Focusable for DiffView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.select.focus.clone()
    }
}

impl DiffView {
    pub fn selection(&self) -> Option<DiffSelection> {
        self.select.selection
    }

    pub fn selection_released_at(&self) -> Option<Point<Pixels>> {
        let selected = self.select.selection.is_some_and(|s| !s.is_empty());
        self.select
            .released
            .filter(|_| selected && !self.select.dragging)
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if self.select.selection.take().is_some() {
            cx.notify();
        }
    }

    pub fn selected_text(&self) -> Option<String> {
        let s = self.select.selection.filter(|s| !s.is_empty())?;
        let (from, to) = s.ordered();
        let mut lines = Vec::new();
        for r in from.row..=to.row {
            if self.hidden(r) {
                continue;
            }
            let Some(line) = self.line_at(r, s.column) else {
                continue;
            };
            let start = if r == from.row {
                from.offset.min(line.len())
            } else {
                0
            };
            let end = if r == to.row {
                to.offset.min(line.len())
            } else {
                line.len()
            };
            lines.push(&line[start..end.max(start)]);
        }
        Some(lines.join("\n"))
    }

    pub fn selected_whole_lines(&self) -> Option<String> {
        let s = self.select.selection.filter(|s| !s.is_empty())?;
        let lines: Vec<&str> = s
            .rows()
            .filter(|&r| !self.hidden(r))
            .filter_map(|r| self.line_at(r, s.column))
            .collect();
        Some(lines.join("\n"))
    }

    pub fn side_lines(&self, side: Side) -> &[String] {
        match side {
            Side::Old => &self.old,
            Side::New => &self.new,
        }
    }

    pub fn selected_span(&self) -> Option<(Side, LineOffset, LineOffset)> {
        let (side, first, last) = self.selected_lines()?;
        let (from, to) = self.select.selection?.ordered();
        let line_of = |r: u32| {
            let row = self.rows.get(r as usize)?;
            match side {
                Side::Old => row.old,
                Side::New => row.new,
            }
        };
        let (first, last) = (first - 1, last - 1);
        let len = |line: u32| {
            self.side_lines(side)
                .get(line as usize)
                .map_or(0, String::len)
        };
        let (first_len, last_len) = (len(first), len(last));
        let start = if line_of(from.row) == Some(first) {
            from.offset.min(first_len)
        } else {
            0
        };
        let end = if line_of(to.row) == Some(last) {
            to.offset.min(last_len)
        } else {
            last_len
        };
        Some((side, (first, start), (last, end)))
    }

    pub fn selected_lines(&self) -> Option<(Side, u32, u32)> {
        let s = self.select.selection.filter(|s| !s.is_empty())?;
        let sides = match s.column {
            Column::Old => &[Side::Old][..],
            Column::New => &[Side::New][..],
            Column::Unified => &[Side::New, Side::Old][..],
        };
        sides.iter().find_map(|&side| {
            let mut lines = s.rows().filter(|&r| !self.hidden(r)).filter_map(|r| {
                let row = self.rows.get(r as usize)?;
                match side {
                    Side::Old => row.old,
                    Side::New => row.new,
                }
            });
            let first = lines.next()?;
            let end = lines.next_back().unwrap_or(first);
            Some((side, first + 1, end + 1))
        })
    }

    pub fn select_side(&mut self, column: Column, cx: &mut Context<Self>) {
        let column = self.fit_column(column);
        let rows = (0..self.rows.len() as u32).filter(|&r| self.line_at(r, column).is_some());
        let (mut first, mut last) = (None, None);
        for r in rows {
            first.get_or_insert(r);
            last = Some(r);
        }
        let (Some(first), Some(last)) = (first, last) else {
            return;
        };
        let end = self.line_at(last, column).map_or(0, str::len);
        self.select.selection = Some(DiffSelection {
            column,
            anchor: TextPoint {
                row: first,
                offset: 0,
            },
            head: TextPoint {
                row: last,
                offset: end,
            },
        });
        cx.notify();
    }

    pub(crate) fn fit_column(&self, column: Column) -> Column {
        match (self.layout(), column) {
            (DiffMode::Unified, _) => Column::Unified,
            (DiffMode::SideBySide, Column::Unified) => Column::New,
            (DiffMode::SideBySide, c) => c,
        }
    }

    pub(crate) fn hidden(&self, row: u32) -> bool {
        let ix = self.to_shown.get(row as usize).copied().unwrap_or(NONE);
        ix == NONE || matches!(self.shown.get(ix as usize), Some(Shown::Fold { .. }) | None)
    }

    pub(crate) fn line_at(&self, row: u32, column: Column) -> Option<&str> {
        let r = self.rows.get(row as usize)?;
        let (side, line) = match column {
            Column::Old => (Side::Old, r.old?),
            Column::New => (Side::New, r.new?),
            Column::Unified => match r.new {
                Some(n) => (Side::New, n),
                None => (Side::Old, r.old?),
            },
        };
        let lines = match side {
            Side::Old => &self.old,
            Side::New => &self.new,
        };
        lines.get(line as usize).map(String::as_str)
    }

    pub(crate) fn selected_range(&self, row: u32, side: Side, len: usize) -> Option<Range<usize>> {
        let s = self.select.selection.filter(|s| !s.is_empty())?;
        let matches = match s.column {
            Column::Unified => true,
            Column::Old => side == Side::Old,
            Column::New => side == Side::New,
        };
        let (from, to) = s.ordered();
        if !matches || row < from.row || row > to.row {
            return None;
        }
        let start = if row == from.row {
            from.offset.min(len)
        } else {
            0
        };
        let end = if row == to.row {
            to.offset.min(len)
        } else {
            len
        };
        (start < end).then_some(start..end)
    }

    pub(crate) fn press(
        &mut self,
        at: TextPoint,
        column: Column,
        clicks: usize,
        shift: bool,
        cx: &mut Context<Self>,
    ) {
        self.select.last_column = column;
        let line = self.line_at(at.row, column).unwrap_or("");
        let point = |offset| TextPoint {
            row: at.row,
            offset,
        };
        let (anchor, head) = match clicks {
            2 => {
                let w = word_at(line, at.offset.min(line.len()));
                (point(w.start), point(w.end))
            }
            n if n >= 3 => (point(0), point(line.len())),
            _ => match self
                .select
                .selection
                .filter(|s| shift && s.column == column)
            {
                Some(s) => (s.anchor, at),
                None => (at, at),
            },
        };
        self.select.selection = Some(DiffSelection {
            column,
            anchor,
            head,
        });
        self.select.dragging = clicks == 1;
        cx.notify();
    }

    pub(crate) fn copy_selection(
        &mut self,
        _: &CopySelection,
        _: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let selected = self.selected_text().map(ClipboardItem::new_string);
        match selected.or_else(|| self.caret_line_item()) {
            Some(item) => cx.write_to_clipboard(item),
            None => cx.propagate(),
        }
    }

    pub(crate) fn on_select_side(
        &mut self,
        _: &SelectSide,
        _: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        self.select_side(self.select.last_column, cx);
    }

    pub(crate) fn on_clear(
        &mut self,
        _: &ClearSelection,
        _: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.select.selection.is_some() {
            self.clear_selection(cx);
        } else {
            cx.propagate();
        }
    }
}

#[cfg(test)]
#[path = "diff_view_select_tests.rs"]
mod tests;
