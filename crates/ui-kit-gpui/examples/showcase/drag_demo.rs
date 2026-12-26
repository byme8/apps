use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};
use ui_kit_gpui::drag::{DragPreview, DropSide, drop_beside, drop_into};
use ui_kit_gpui::theme::{palette, radius, space};

use crate::Showcase;
use crate::page::page;

const ROWS: [&str; 3] = ["Columns", "Widths", "Release notes"];
const WIDTH: f32 = 240.0;
const ROW: f32 = 32.0;
const BOX: f32 = 96.0;
const REFUSES_ALPHA: f32 = 0.4;

#[derive(Default)]
pub struct Demo {
    last: Option<SharedString>,
}

struct DraggedRow(&'static str);

pub fn page_view(s: &mut Showcase, _: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let last = s.drag.last.clone();
    let last = last.unwrap_or("Drag a row onto a box".into());
    let rows = ROWS.into_iter().map(|title| {
        div()
            .id(title)
            .flex()
            .items_center()
            .h(px(ROW))
            .px(px(space::BUTTON_PAD_X))
            .rounded(px(radius::ROW))
            .hover(move |s| s.bg(p.control_hover))
            .child(title)
            .on_drag(DraggedRow(title), |row, offset, _, cx| {
                cx.new(|_| DragPreview::new(row.0).detail("a row").beside(offset))
            })
    });
    let target = |title: &'static str| {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(WIDTH))
            .h(px(BOX))
            .rounded(px(radius::BUTTON))
            .bg(p.sidebar)
            .child(title)
    };
    let takes = drop_into(
        target("Takes a row"),
        radius::BUTTON,
        cx.listener(|s, row: &DraggedRow, _, cx| {
            s.drag.last = Some(format!("Dropped {}", row.0).into());
            cx.notify();
        }),
    );
    let beside = |title: &'static str, side: DropSide| {
        drop_beside(
            target(title),
            side,
            cx.listener(move |s, row: &DraggedRow, _, cx| {
                let side = match side {
                    DropSide::Above => "above",
                    DropSide::Below => "below",
                };
                s.drag.last = Some(format!("Dropped {} {side}", row.0).into());
                cx.notify();
            }),
        )
    };
    let above = beside("Lands above", DropSide::Above);
    let below = beside("Lands below", DropSide::Below);
    let refuses = target("Takes nothing").when(cx.has_active_drag(), |d| d.opacity(REFUSES_ALPHA));
    page(
        "Drag",
        "The picture hangs beside the pointer. What takes the drop is framed; what is reordered has a bar on the side where the row lands; what takes nothing is dimmed for the whole drag.",
    )
    .child(div().text_color(p.text_dim).child(last))
    .child(div().w(px(WIDTH)).children(rows))
    .child(div().flex().gap(px(space::ITEM_X)).child(takes).child(refuses))
    .child(div().flex().gap(px(space::ITEM_X)).child(above).child(below))
    .into_any_element()
}
