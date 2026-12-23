use gpui::{AnyElement, Context, Div, DragMoveEvent, Empty, Rgba, Window, div, prelude::*, px};

use crate::app::DiskView;
use crate::theme::{self, layout, text};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::widgets;

mod body;
mod marked_list;

use body::body;

const KEY_LEGEND: [(&str, &str); 6] = [
    ("↑ ↓", "Move through a folder"),
    ("→  ←", "Open a folder, go back"),
    ("Backspace", "Go up one folder"),
    ("Enter", "Show in Explorer"),
    ("Double-click", "Make a folder the first column"),
    ("Shift+Del", "Delete permanently"),
];

#[derive(Default)]
pub struct InspectorUi {
    width: Option<f32>,
    share: [Option<Tween>; 2],
}

struct ResizeInspector;

pub fn render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let now = view.now();
    if view.state.tree.is_none() {
        return div().into_any_element();
    }
    let width = clamp_width(
        view.inspector.width.unwrap_or(layout::INSPECTOR_WIDTH),
        window,
    );
    let body = body(&view.state, &mut view.inspector, now, window, cx);
    let card = div()
        .id("inspector")
        .relative()
        .w(px(width))
        .h_full()
        .bg(theme::palette().popover)
        .border_1()
        .border_color(theme::palette().line)
        .rounded(px(theme::radius::CARD))
        .on_drag_move::<ResizeInspector>(cx.listener(
            |this, e: &DragMoveEvent<ResizeInspector>, window, cx| {
                let wanted = f32::from(window.viewport_size().width - e.event.position.x)
                    - layout::INSPECTOR_GAP;
                this.inspector.width = Some(clamp_width(wanted, window));
                cx.notify();
            },
        ))
        .child(
            div()
                .id("inspector-scroll")
                .size_full()
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_h_full()
                        .p(px(layout::INSPECTOR_PAD))
                        .child(body)
                        .child(div().flex_1())
                        .child(legend().inspect_as("key legend")),
                ),
        )
        .child(
            div()
                .id("inspector-resize")
                .absolute()
                .left(px(-3.0))
                .top_0()
                .h_full()
                .w(px(6.0))
                .occlude()
                .cursor_col_resize()
                .on_drag(ResizeInspector, |_, _, _, cx| cx.new(|_| Empty)),
        )
        .inspect_as("inspector");
    div()
        .flex_none()
        .h_full()
        .px(px(layout::INSPECTOR_GAP))
        .pb(px(layout::INSPECTOR_GAP))
        .child(card)
        .into_any_element()
}

fn clamp_width(width: f32, window: &Window) -> f32 {
    let viewport = f32::from(window.viewport_size().width);
    let max = (viewport - layout::COL_WIDTH - 2.0 * layout::INSPECTOR_GAP)
        .max(layout::INSPECTOR_MIN_WIDTH);
    width.clamp(layout::INSPECTOR_MIN_WIDTH, max)
}

fn legend() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .min_h(px(layout::KEYS_HEIGHT))
        .pt(px(26.0))
        .gap(px(12.0))
        .child(separator())
        .child(widgets::key_legend(&KEY_LEGEND))
}

fn separator() -> Div {
    div().flex_none().h(px(1.0)).bg(theme::palette().line)
}

fn small(s: String, color: Rgba) -> Div {
    div().text_size(px(text::SMALL)).text_color(color).child(s)
}
