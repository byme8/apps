use gpui::{ClipboardItem, Context, Window, point, px};

use crate::copied_line::{copied_line, is_copied_line};
use crate::diff_view::DiffView;
use crate::diff_view_edit::Pos;
use crate::diff_view_edit_bind::*;
use crate::diff_view_inline::columns;
use crate::diff_view_row::{ROW_HEIGHT, TEXT_PAD};
use crate::diff_view_select_mouse::offset_for_column;
use crate::diff_view_wrap::wrap;
use crate::text_field_word::{
    next_word_end, next_word_start, previous_word_start, previous_word_stop,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Left,
    Right,
    WordLeft,
    WordRight,
    WordStop,
    WordEnd,
    Home,
    End,
    LineStart,
    Lines(i64),
    DocStart,
    DocEnd,
}

fn prev_boundary(s: &str, i: usize) -> usize {
    s[..i].char_indices().next_back().map_or(0, |(j, _)| j)
}

fn next_boundary(s: &str, i: usize) -> usize {
    s[i..].chars().next().map_or(i, |c| i + c.len_utf8())
}

impl DiffView {
    fn page_lines(&self) -> i64 {
        let h = f32::from(self.scroll.0.borrow().base_handle.bounds().size.height);
        ((h / ROW_HEIGHT) as i64 - 1).max(1)
    }

    fn moved(&self, from: Pos, m: Move) -> Pos {
        let line = &self.new[from.line as usize];
        let last = self.new.len() as u32 - 1;
        let at = |line: u32, offset: usize| Pos { line, offset };
        match m {
            Move::Left if from.offset > 0 => at(from.line, prev_boundary(line, from.offset)),
            Move::WordLeft if from.offset > 0 => {
                at(from.line, previous_word_start(line, from.offset))
            }
            Move::Left | Move::WordLeft if from.line > 0 => {
                at(from.line - 1, self.line_len(from.line - 1))
            }
            Move::Right if from.offset < line.len() => {
                at(from.line, next_boundary(line, from.offset))
            }
            Move::WordRight if from.offset < line.len() => {
                at(from.line, next_word_start(line, from.offset))
            }
            Move::Right | Move::WordRight if from.line < last => at(from.line + 1, 0),
            Move::Left | Move::WordLeft | Move::Right | Move::WordRight => from,
            Move::Home => {
                let indent = line.len() - line.trim_start().len();
                at(from.line, if from.offset == indent { 0 } else { indent })
            }
            Move::End => at(from.line, line.len()),
            Move::LineStart => at(from.line, 0),
            Move::WordStop => {
                let from = if from.offset == 0 {
                    self.moved(from, Move::Left)
                } else {
                    from
                };
                let line = &self.new[from.line as usize];
                at(from.line, previous_word_stop(line, from.offset))
            }
            Move::WordEnd => {
                let from = if from.offset == line.len() {
                    self.moved(from, Move::Right)
                } else {
                    from
                };
                let line = &self.new[from.line as usize];
                at(from.line, next_word_end(line, from.offset))
            }
            Move::DocStart => at(0, 0),
            Move::DocEnd => self.end_pos(),
            Move::Lines(n) => {
                let target = from.line as i64 + n;
                if target < 0 {
                    return at(0, 0);
                }
                if target > last as i64 {
                    return self.end_pos();
                }
                let goal = self
                    .edit
                    .goal
                    .unwrap_or_else(|| columns(&line[..from.offset]));
                let t = target as u32;
                at(t, offset_for_column(&self.new[t as usize], goal))
            }
        }
    }

    fn step(&mut self, m: Move, select: bool, cx: &mut Context<Self>) {
        let Some((anchor, head)) = self.cursor() else {
            return cx.propagate();
        };
        let head = match m {
            Move::Lines(n) if !select && anchor != head => {
                self.edit.goal = None;
                if n < 0 {
                    anchor.min(head)
                } else {
                    anchor.max(head)
                }
            }
            _ => head,
        };
        let target = match m {
            Move::Left if !select && anchor != head => anchor.min(head),
            Move::Right if !select && anchor != head => anchor.max(head),
            _ => self.moved(head, m),
        };
        let goal = match m {
            Move::Lines(_) => Some(
                self.edit
                    .goal
                    .unwrap_or_else(|| columns(&self.new[head.line as usize][..head.offset])),
            ),
            _ => None,
        };
        self.set_cursor(if select { anchor } else { target }, target);
        self.edit.goal = goal;
        self.reveal_caret();
        cx.notify();
    }

    fn erase(&mut self, m: Move, cx: &mut Context<Self>) {
        let Some((anchor, head)) = self.cursor() else {
            return cx.propagate();
        };
        let range = if anchor != head {
            (anchor, head)
        } else {
            (self.moved(head, m), head)
        };
        if range.0 != range.1 {
            self.replace(range, "", anchor == head, cx);
        }
    }

    fn erase_to_line_start(&mut self, cx: &mut Context<Self>) {
        let Some((anchor, head)) = self.cursor() else {
            return cx.propagate();
        };
        let from = if anchor != head {
            anchor
        } else if head.offset == 0 {
            self.moved(head, Move::Left)
        } else {
            self.moved(head, Move::LineStart)
        };
        if from != head {
            self.replace((from, head), "", false, cx);
        }
    }

    pub(crate) fn caret_line_item(&self) -> Option<ClipboardItem> {
        self.whole_caret_line().map(|(item, _)| item)
    }

    fn visible_caret(&self) -> Option<Pos> {
        let (_, head) = self.cursor()?;
        let s = self.selection().filter(|s| s.is_empty())?;
        self.rows.get(s.head.row as usize)?.new?;
        Some(head)
    }

    fn whole_caret_line(&self) -> Option<(ClipboardItem, (Pos, Pos))> {
        let line = self.visible_caret()?.line;
        let range = self.whole_line(line);
        (range.0 != range.1).then(|| (copied_line(&self.new[line as usize]), range))
    }

    fn paste_above(&mut self, line: &str, caret: Pos, cx: &mut Context<Self>) {
        let start = Pos {
            line: caret.line,
            offset: 0,
        };
        self.replace((start, start), line, false, cx);
        let moved = Pos {
            line: self.cursor().map_or(caret.line, |(_, head)| head.line),
            offset: caret.offset,
        };
        self.set_cursor(moved, moved);
        self.reveal_caret();
    }

    fn whole_line(&self, line: u32) -> (Pos, Pos) {
        let start = Pos { line, offset: 0 };
        let end = self.moved(start, Move::End);
        if end == self.end_pos() {
            (self.moved(start, Move::Left), end)
        } else {
            (start, self.moved(end, Move::Right))
        }
    }

    fn insert(&mut self, text: &str, cx: &mut Context<Self>) {
        match self.cursor() {
            Some(range) => self.replace(range, text, false, cx),
            None => cx.propagate(),
        }
    }

    pub(crate) fn reveal_caret(&mut self) {
        let Some((_, head)) = self.cursor() else {
            return;
        };
        let row = self
            .edit
            .new_rows
            .get(head.line as usize)
            .copied()
            .unwrap_or(0) as usize;
        let shown = self.to_shown.get(row).copied().unwrap_or(0) as usize;
        let line = &self.new[head.line as usize];
        let seg = if self.wrap.active() {
            wrap(line, self.wrap.cols)
                .iter()
                .rposition(|(b, _)| b.start <= head.offset)
                .unwrap_or(0)
        } else {
            0
        };
        let display = self.wrap.span(shown).start + seg;
        let base = self.scroll.0.borrow().base_handle.clone();
        let height = f32::from(base.bounds().size.height);
        let scrolled = -f32::from(base.offset().y);
        let (top, bottom) = (
            display as f32 * ROW_HEIGHT,
            (display + 1) as f32 * ROW_HEIGHT,
        );
        if top < scrolled {
            base.set_offset(point(base.offset().x, px(-top)));
        } else if height > 0.0 && bottom > scrolled + height {
            base.set_offset(point(base.offset().x, px(-(bottom - height))));
        }
        if !self.wrap.active() {
            let x = columns(&line[..head.offset]) as f32 * self.char_width;
            let room = (self.text_width - 2.0 * TEXT_PAD - self.char_width).max(0.0);
            let left = self.hscroll.x();
            if x < left {
                self.hscroll.scroll_by(x - left);
            } else if x > left + room {
                self.hscroll.scroll_by(x - left - room);
            }
        }
    }

    fn newline(&mut self, cx: &mut Context<Self>) {
        let Some((anchor, head)) = self.cursor() else {
            return cx.propagate();
        };
        let line = &self.new[anchor.min(head).line as usize];
        let indent = &line[..line.len() - line.trim_start().len()];
        let indent = &indent[..indent.len().min(anchor.min(head).offset)];
        self.insert(&format!("\n{indent}"), cx);
    }

    fn indent(&mut self, cx: &mut Context<Self>) {
        let Some((_, head)) = self.cursor() else {
            return cx.propagate();
        };
        let tab = if self.new[head.line as usize].starts_with('\t') {
            "\t"
        } else {
            "    "
        };
        self.insert(tab, cx);
    }

    fn cut(&mut self, cx: &mut Context<Self>) {
        let selected = self.cursor().filter(|(a, h)| a != h).map(|range| {
            let text = self.text_between(range.0, range.1);
            (ClipboardItem::new_string(text), range)
        });
        let Some((item, range)) = selected.or_else(|| self.whole_caret_line()) else {
            return cx.propagate();
        };
        cx.write_to_clipboard(item);
        self.replace(range, "", false, cx);
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            return cx.propagate();
        };
        let Some(text) = item.text() else {
            return cx.propagate();
        };
        match self.visible_caret().filter(|_| is_copied_line(&item)) {
            Some(caret) => self.paste_above(&text, caret, cx),
            None => self.insert(&text, cx),
        }
    }

    fn history(&mut self, redo: bool, cx: &mut Context<Self>) {
        if !self.edit.on {
            return cx.propagate();
        }
        if redo {
            self.redo(cx)
        } else {
            self.undo(cx)
        };
    }

    pub(crate) fn edit_actions(&self, root: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        use gpui::InteractiveElement as _;
        macro_rules! on {
            ($root:expr, $($action:ty => $body:expr),* $(,)?) => {
                $root$(.on_action(cx.listener(|t: &mut Self, _: &$action, _: &mut Window, cx: &mut Context<Self>| {
                    let body: fn(&mut Self, &mut Context<Self>) = $body;
                    body(t, cx)
                })))*
            };
        }
        let page = self.page_lines();
        let root = root
            .on_action(
                cx.listener(move |t, _: &PageUp, _, cx| t.step(Move::Lines(-page), false, cx)),
            )
            .on_action(
                cx.listener(move |t, _: &PageDown, _, cx| t.step(Move::Lines(page), false, cx)),
            )
            .on_action(
                cx.listener(move |t, _: &SelectPageUp, _, cx| t.step(Move::Lines(-page), true, cx)),
            )
            .on_action(
                cx.listener(move |t, _: &SelectPageDown, _, cx| {
                    t.step(Move::Lines(page), true, cx)
                }),
            );
        on!(root,
            Left => |t, cx| t.step(Move::Left, false, cx),
            Right => |t, cx| t.step(Move::Right, false, cx),
            Up => |t, cx| t.step(Move::Lines(-1), false, cx),
            Down => |t, cx| t.step(Move::Lines(1), false, cx),
            SelectLeft => |t, cx| t.step(Move::Left, true, cx),
            SelectRight => |t, cx| t.step(Move::Right, true, cx),
            SelectUp => |t, cx| t.step(Move::Lines(-1), true, cx),
            SelectDown => |t, cx| t.step(Move::Lines(1), true, cx),
            WordLeft => |t, cx| t.step(Move::WordStop, false, cx),
            WordRight => |t, cx| t.step(Move::WordEnd, false, cx),
            SelectWordLeft => |t, cx| t.step(Move::WordStop, true, cx),
            SelectWordRight => |t, cx| t.step(Move::WordEnd, true, cx),
            LineStart => |t, cx| t.step(Move::LineStart, false, cx),
            SelectLineStart => |t, cx| t.step(Move::LineStart, true, cx),
            DeleteToLineStart => |t, cx| t.erase_to_line_start(cx),
            Home => |t, cx| t.step(Move::Home, false, cx),
            End => |t, cx| t.step(Move::End, false, cx),
            SelectHome => |t, cx| t.step(Move::Home, true, cx),
            SelectEnd => |t, cx| t.step(Move::End, true, cx),
            DocStart => |t, cx| t.step(Move::DocStart, false, cx),
            DocEnd => |t, cx| t.step(Move::DocEnd, false, cx),
            SelectDocStart => |t, cx| t.step(Move::DocStart, true, cx),
            SelectDocEnd => |t, cx| t.step(Move::DocEnd, true, cx),
            Backspace => |t, cx| t.erase(Move::Left, cx),
            Delete => |t, cx| t.erase(Move::Right, cx),
            WordBackspace => |t, cx| t.erase(Move::WordLeft, cx),
            WordDelete => |t, cx| t.erase(Move::WordRight, cx),
            Newline => |t, cx| t.newline(cx),
            Indent => |t, cx| t.indent(cx),
            Undo => |t, cx| t.history(false, cx),
            Redo => |t, cx| t.history(true, cx),
            Cut => |t, cx| t.cut(cx),
            Paste => |t, cx| t.paste(cx),
        )
    }
}
