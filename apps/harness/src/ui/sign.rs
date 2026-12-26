use gpui::{Div, FontWeight, Rgba, Window, div, prelude::*, px};
use ui_kit_gpui::spinner::spinner;

pub const SIZE: f32 = 14.0;
const DISC_TEXT: f32 = 9.0;
const DISC_SIZE: f32 = 13.0;

pub fn disc(mark: &'static str, fill: Rgba, ink: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(DISC_SIZE))
        .rounded_full()
        .bg(fill)
        .text_color(ink)
        .text_size(px(DISC_TEXT))
        .line_height(px(DISC_SIZE))
        .font_weight(FontWeight::BOLD)
        .child(mark)
}

pub fn working(now: f64, color: Rgba, window: &Window) -> impl IntoElement {
    window.request_animation_frame();
    spinner(now, SIZE, color)
}
