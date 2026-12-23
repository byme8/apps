use gpui::{App, ContainerQuery, Div, Pixels, container_query, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::{elevation, glyph, icons};

const TITLE: &str = "No messages yet";
const ABOUT: &str = "Send a message to start the conversation.";
const TILE: f32 = 36.0;
const GLYPH: f32 = 18.0;
const TILE_BELOW: f32 = 16.0;
const TITLE_SIZE: f32 = 17.0;
const TITLE_LINE: f32 = 24.0;
const ABOUT_ABOVE: f32 = 4.0;

const WITH_ABOUT: f32 = TITLE_LINE + ABOUT_ABOVE + text::LINE_BODY;
const WITH_TILE: f32 = TILE + TILE_BELOW + WITH_ABOUT;

pub fn fitting(about: Option<&'static str>) -> ContainerQuery {
    container_query(move |room, _, cx| {
        let clear = room.height - px(2.0 * space::GUTTER);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(render(about.unwrap_or(ABOUT), clear, cx))
    })
}

fn render(about: &'static str, room: Pixels, cx: &App) -> Div {
    let p = palette();
    let tile = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(TILE))
        .mb(px(TILE_BELOW))
        .rounded(px(radius::ROW))
        .border_1()
        .border_color(p.line)
        .bg(p.popover)
        .shadow(elevation::card())
        .child(icons::glyph(glyph::CHAT, GLYPH, p.text, cx));
    div()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .when(room >= px(WITH_TILE), |all| all.child(tile))
        .child(
            div()
                .text_size(px(TITLE_SIZE))
                .line_height(px(TITLE_LINE))
                .font_weight(theme::STRONG)
                .text_color(p.text)
                .child(TITLE),
        )
        .when(room >= px(WITH_ABOUT), |all| {
            all.child(
                div()
                    .mt(px(ABOUT_ABOVE))
                    .text_size(px(text::BODY))
                    .line_height(px(text::LINE_BODY))
                    .text_color(p.text_dim)
                    .child(about),
            )
        })
}
