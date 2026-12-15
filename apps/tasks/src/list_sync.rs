use gpui::{
    App, Bounds, Context, IntoElement, ListOffset, ListState, Pixels, Styled, Window, canvas, px,
};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::scrollbar;
use ui_kit_gpui::table::SECTION_ROW_HEIGHT;

use crate::model::{Model, Row, RowKey};
use crate::shell::Shell;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Header,
    Note,
    Process,
}

impl Kind {
    fn height(self) -> f32 {
        match self {
            Kind::Header => SECTION_ROW_HEIGHT,
            Kind::Note | Kind::Process => ROW_HEIGHT,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Shown {
    kind: Kind,
    key: Option<RowKey>,
}

pub fn shown(model: &Model) -> Vec<Shown> {
    model
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| Shown {
            kind: match row {
                Row::Hint | Row::Note => Kind::Note,
                Row::Header { .. } => Kind::Header,
                Row::Process { .. } => Kind::Process,
            },
            key: model.key_at(i),
        })
        .collect()
}

pub fn sync(list: &ListState, old: &[Shown], new: &[Shown]) {
    let top = list.logical_scroll_top();
    let same = |(a, b): &(&Shown, &Shown)| a.kind == b.kind;
    let prefix = old.iter().zip(new).take_while(same).count();
    let room = old.len().min(new.len()) - prefix;
    let suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(same)
        .count();
    let (old_end, new_end) = (old.len() - suffix, new.len() - suffix);
    if prefix < old_end || prefix < new_end {
        list.splice(prefix..old_end, 0);
        insert(list, prefix, &new[prefix..new_end]);
    }
    if list.is_scrollbar_dragging() {
        return;
    }
    let y = height(&old[..top.item_ix.min(old.len())]) + f32::from(top.offset_in_item);
    let target = header_above(old, top.item_ix)
        .and_then(|h| {
            let key = old[h].key?;
            let n = new.iter().position(|r| r.key == Some(key))?;
            let end = new[n + 1..]
                .iter()
                .position(|r| r.kind == Kind::Header)
                .map_or(new.len(), |e| n + 1 + e);
            let last = new[end - 1].kind.height();
            let room = (height(&new[n..end]) - last).max(0.);
            Some(height(&new[..n]) + (y - height(&old[..h])).clamp(0., room))
        })
        .unwrap_or(y);
    scrollbar::quietly(list, || list.scroll_to(offset_at(new, target)));
}

fn insert(list: &ListState, mut at: usize, rows: &[Shown]) {
    for run in rows.chunk_by(|a, b| a.kind.height() == b.kind.height()) {
        list.splice(at..at, run.len());
        let _ = list
            .clone()
            .with_uniform_item_height(px(run[0].kind.height()));
        at += run.len();
    }
}

pub fn height_keeper(
    cx: &mut Context<Shell>,
    min_width: f32,
    x_overflow: bool,
) -> impl IntoElement {
    let this = cx.entity().downgrade();
    let keep = move |_: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
        let _ = this.update(cx, |shell, _| {
            if (px(min_width) > shell.columns.scroll_x.bounds().size.width) != x_overflow {
                window.on_next_frame(|window, _| window.refresh());
            }
            let width = shell.list.viewport_bounds().size.width;
            if std::mem::replace(&mut shell.list_width, width) != width {
                let top = shell.list.logical_scroll_top();
                shell.list.splice(0..shell.list.item_count(), 0);
                insert(&shell.list, 0, &shell.list_rows);
                scrollbar::quietly(&shell.list, || shell.list.scroll_to(top));
            }
        });
    };
    canvas(keep, |_, _, _, _| {}).absolute().size_0()
}

fn height(rows: &[Shown]) -> f32 {
    rows.iter().map(|r| r.kind.height()).sum()
}

fn header_above(rows: &[Shown], ix: usize) -> Option<usize> {
    let last = ix.min(rows.len().checked_sub(1)?);
    (0..=last).rev().find(|&i| rows[i].kind == Kind::Header)
}

fn offset_at(rows: &[Shown], y: f32) -> ListOffset {
    let mut top = 0.;
    for (item_ix, r) in rows.iter().enumerate() {
        let h = r.kind.height();
        if y < top + h {
            return ListOffset {
                item_ix,
                offset_in_item: px(y - top),
            };
        }
        top += h;
    }
    ListOffset {
        item_ix: rows.len(),
        offset_in_item: px(0.),
    }
}
