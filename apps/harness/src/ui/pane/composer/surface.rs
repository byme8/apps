use gpui::{AnyElement, Div, ExternalPaths, FocusHandle, MouseButton, Rgba, div, prelude::*, px};
use ui_kit_gpui::elevation;
use ui_kit_gpui::theme::{self, ModeKind, palette, radius, space};

pub const OVERLAP: f32 = radius::COMPOSER;
pub const FIELD_PAD_X: f32 = 16.0;
pub const PANEL_INSET: f32 = 22.0;

const PANE: &str = "pane";
const FIELD_LINE: f32 = 22.75;
const FIELD_PAD_TOP: f32 = 16.0;
const FIELD_PAD_BOTTOM: f32 = 8.0;
const EDGE_DARK: f32 = 0.72;
const EDGE_LIGHT: f32 = 0.75;
const FILL_DARK: f32 = 0.82;
const FIELD_LINES: f32 = 2.0;
const FIELD_LINES_SHORT: f32 = 1.0;
const DROP_FILL: f32 = 0.08;
const FOOT_GAP: f32 = 8.0;
const OPTIONS_PAD_Y: f32 = (space::WIDE_BUTTON_HEIGHT - space::CONTROL_HEIGHT) / 2.0;

pub fn column() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_initial()
        .min_h_0()
        .w_full()
        .px(px(space::GUTTER))
        .pb(px(space::INSET_PAD))
}

pub fn attached(part: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_initial()
        .min_h_0()
        .mx(px(PANEL_INSET))
        .mb(px(-OVERLAP))
        .child(part)
}

fn tones() -> (Rgba, Rgba) {
    let p = palette();
    match theme::mode() {
        ModeKind::Dark => (
            theme::lerp(p.canvas, p.line, EDGE_DARK),
            theme::lerp(p.canvas, p.popover, FILL_DARK),
        ),
        ModeKind::Light => (theme::lerp(p.canvas, p.line, EDGE_LIGHT), p.popover),
    }
}

pub fn upper_panel() -> Div {
    let (edge, fill) = tones();
    div()
        .w_full()
        .min_h_0()
        .flex()
        .flex_col()
        .flex_initial()
        .rounded_t(px(radius::COMPOSER))
        .border_1()
        .border_b_0()
        .border_color(edge)
        .bg(fill)
}

pub fn message_box() -> Div {
    let p = palette();
    let (edge, fill) = tones();
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .rounded(px(radius::COMPOSER))
        .border_1()
        .border_color(edge)
        .bg(fill)
        .shadow(elevation::composer())
        .group_drag_over::<ExternalPaths>(PANE, move |style| {
            style
                .border_color(p.primary)
                .bg(theme::lerp(p.popover, p.accent, DROP_FILL))
        })
}

pub fn above_field(part: AnyElement) -> Div {
    div().flex().flex_col().flex_none().w_full().child(part)
}

pub fn typing_area(field: FocusHandle, content: impl IntoElement, is_short: bool) -> Div {
    let lines = if is_short {
        FIELD_LINES_SHORT
    } else {
        FIELD_LINES
    };
    div()
        .w_full()
        .min_h(px(lines * FIELD_LINE + FIELD_PAD_TOP + FIELD_PAD_BOTTOM))
        .px(px(FIELD_PAD_X))
        .pt(px(FIELD_PAD_TOP))
        .pb(px(FIELD_PAD_BOTTOM))
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.focus(&field, cx);
            window.prevent_default();
        })
        .child(content)
}

pub fn foot(options: Option<AnyElement>, actions: AnyElement) -> Div {
    div()
        .w_full()
        .flex()
        .items_end()
        .gap(px(FOOT_GAP))
        .px(px(space::INSET_PAD_Y))
        .pb(px(space::INSET_PAD_Y))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .py(px(OPTIONS_PAD_Y))
                .children(options),
        )
        .child(div().flex_none().child(actions))
}
