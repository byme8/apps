use std::ops::Range;

use gpui::{ListOffset, Pixels, Point, point, px};

use super::model::{Section, SectionKey};
use super::tree::anchoring::first_kept;
use super::tree::folding;
use super::{Sidebar, Spot};

pub(super) const SIDE_MARGIN: f32 = 8.0;
pub(super) const ROW_PAD: f32 = 10.0;
pub(super) const HEADER_HEIGHT: f32 = 40.0;
pub(super) const THREAD_HEIGHT: f32 = 37.0;
pub(super) const SETTLED_HEIGHT: f32 = 53.0;
pub(super) const EMPTY_HEIGHT: f32 = 28.0;

#[derive(Clone, Copy)]
pub(super) enum Line {
    Header(usize),
    Thread(usize, usize),
    Settled(usize, usize),
    Empty,
}

impl Line {
    fn height(self) -> f32 {
        match self {
            Line::Header(_) => HEADER_HEIGHT,
            Line::Thread(..) => THREAD_HEIGHT,
            Line::Settled(..) => SETTLED_HEIGHT,
            Line::Empty => EMPTY_HEIGHT,
        }
    }
}

pub(super) fn lines_of(sections: &[Section]) -> Vec<Line> {
    let mut lines = Vec::new();
    for (at, section) in sections.iter().enumerate() {
        if section.key == SectionKey::Settled {
            lines.extend((0..section.rows.len()).map(|row| Line::Settled(at, row)));
            continue;
        }
        lines.push(Line::Header(at));
        if section.collapsed {
            continue;
        }
        if section.rows.is_empty() {
            lines.push(Line::Empty);
        }
        let shown = folding::shown(&section.rows).into_iter();
        lines.extend(shown.map(|row| Line::Thread(at, row)));
    }
    lines
}

fn top_of(lines: &[Line], at: usize) -> f32 {
    lines.iter().take(at).map(|line| line.height()).sum()
}

fn height_of(spots: &[Option<Spot>], thread: f32) -> f32 {
    let height = |spot: &Option<Spot>| match spot {
        Some(Spot::Header(_)) => HEADER_HEIGHT,
        Some(Spot::Thread(_)) => thread,
        None => EMPTY_HEIGHT,
    };
    spots.iter().map(height).sum()
}

fn offset_at(lines: &[Line], down: f32) -> ListOffset {
    let mut left = down;
    for (at, line) in lines.iter().enumerate() {
        if left < line.height() {
            return ListOffset {
                item_ix: at,
                offset_in_item: px(left),
            };
        }
        left -= line.height();
    }
    ListOffset {
        item_ix: lines.len(),
        offset_in_item: px(0.0),
    }
}

struct Change {
    replaced: Range<usize>,
    count: usize,
}

impl Change {
    fn between(before: &[Option<Spot>], after: &[Option<Spot>]) -> Self {
        let kept = before.iter().zip(after);
        let start = kept.take_while(|(old, new)| old == new).count();
        let (old, new) = (&before[start..], &after[start..]);
        let kept = old.iter().rev().zip(new.iter().rev());
        let end = kept.take_while(|(old, new)| old == new).count();
        Self {
            replaced: start..before.len() - end,
            count: new.len() - end,
        }
    }

    fn is_none(&self) -> bool {
        self.replaced.is_empty() && self.count == 0
    }

    fn kept_top(&self, top: ListOffset) -> Option<ListOffset> {
        let is_at_start = top.item_ix == 0 && top.offset_in_item == px(0.0);
        if is_at_start {
            return Some(top);
        }
        if !self.replaced.contains(&top.item_ix) {
            return None;
        }
        if self.replaced.len() == self.count {
            return Some(top);
        }
        Some(ListOffset {
            item_ix: top.item_ix.min(self.replaced.start + self.count),
            offset_in_item: px(0.0),
        })
    }
}

impl Sidebar {
    pub(super) fn shown_spots(&self) -> Vec<Option<Spot>> {
        self.lines.iter().map(|line| self.spot(*line)).collect()
    }

    pub(super) fn relist(&self, before: &[Option<Spot>]) {
        let after = self.shown_spots();
        let change = Change::between(before, &after);
        if change.is_none() {
            return;
        }
        let top = self.scroll.logical_scroll_top();
        let anchor = first_kept(before, &after, top.item_ix);
        let added = change.replaced.start..change.replaced.start + change.count;
        self.scroll.splice(change.replaced.clone(), change.count);
        self.scroll.remeasure_items(added);
        let Some(kept) = change.kept_top(top) else {
            return;
        };
        let is_at_start = top.item_ix == 0 && top.offset_in_item == px(0.0);
        let Some(anchor) = anchor.filter(|_| !is_at_start) else {
            self.scroll.scroll_to(kept);
            return;
        };
        let thread = if self.shows_settled() {
            SETTLED_HEIGHT
        } else {
            THREAD_HEIGHT
        };
        let hidden = f32::from(top.offset_in_item);
        let above = height_of(&before[top.item_ix..anchor.before], thread) - hidden;
        let wanted = height_of(&after[..anchor.after], thread) - above;
        self.scroll
            .scroll_to(offset_at(&self.lines, wanted.max(0.0)));
    }

    pub(super) fn list_anew(&self) {
        let count = self.lines.len();
        self.scroll.splice(0..count, count);
        self.scroll.remeasure_items(0..count);
        self.scroll.scroll_to(offset_at(&self.lines, 0.0));
    }

    fn scrolled(&self) -> f32 {
        let top = self.scroll.logical_scroll_top();
        top_of(&self.lines, top.item_ix) + f32::from(top.offset_in_item)
    }

    pub(super) fn reveal(&self) {
        let view = f32::from(self.scroll.viewport_bounds().size.height);
        let shown = self.current().and_then(|spot| self.line_of(&spot));
        let Some(at) = shown.filter(|_| view > 0.0) else {
            return;
        };
        let scrolled = self.scrolled();
        let top = top_of(&self.lines, at);
        let bottom = top + self.lines[at].height();
        let wanted = if top < scrolled {
            top
        } else if bottom > scrolled + view {
            (bottom - view).min(top)
        } else {
            return;
        };
        self.scroll.scroll_to(offset_at(&self.lines, wanted));
    }

    pub(super) fn below(&self, spot: &Spot) -> Option<Point<Pixels>> {
        let line = self.line_of(spot)?;
        let view = self.scroll.viewport_bounds();
        let down = top_of(&self.lines, line + 1) - self.scrolled();
        let down = px(down.clamp(0.0, f32::from(view.size.height)));
        Some(view.origin + point(px(SIDE_MARGIN + ROW_PAD), down))
    }
}
