use gpui::{AnyElement, Context, Div, Role, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::{labelled_as, tip};
use ui_kit_gpui::{dialog, glyph, icons, scrollbar, snapshot};

use super::attachments::{Attached, Attachments, Look};
use crate::ui::pane::Pane;
use crate::ui::pressable::pressable;

const SIDE: f32 = 62.0;
const REMOVE_SIDE: f32 = 26.0;
const REMOVE_GLYPH: f32 = 14.0;
const REMOVE_INSET: f32 = 2.0;
const REMOVE_FILL: f32 = 0.65;
const REMOVE_EDGE: f32 = 0.2;
const ROWS_SHOWN: f32 = 3.0;
const ROW: f32 = SIDE + 2.0 * stroke::HAIRLINE;
const MAX_HEIGHT: f32 = ROWS_SHOWN * ROW + (ROWS_SHOWN - 1.0) * space::ITEM_X;
const ADDING: &str = "Adding the image";

fn frame() -> Div {
    let p = palette();
    div()
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .h(px(ROW))
        .border_1()
        .border_color(p.line)
        .rounded(px(radius::BUTTON))
        .bg(p.canvas)
}

fn small(line: impl IntoElement) -> Div {
    div()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .child(line)
}

fn picture(look: &Look, cx: &Context<Pane>) -> AnyElement {
    let area = div()
        .size(px(SIDE))
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    match look {
        Look::Unread | Look::Reading => area,
        Look::Drawn(drawn) => area.child(drawn.thumbnail(SIDE)),
        Look::Broken => {
            let color = palette().danger_text;
            area.child(icons::glyph(glyph::WARNING, text::BODY, color, cx))
        }
    }
    .into_any_element()
}

fn tile(number: usize, image: &Attached, cx: &mut Context<Pane>) -> AnyElement {
    let id = image.id;
    let shade = theme::tint(theme::hex(0x00_00_00), REMOVE_FILL);
    let mark = icons::glyph(glyph::X, REMOVE_GLYPH, theme::hex(0xFF_FF_FF), cx);
    let remove = pressable(
        div().id(("image-remove", id)),
        format!("Remove image {number}"),
    );
    let remove = remove
        .absolute()
        .top(px(REMOVE_INSET))
        .right(px(REMOVE_INSET))
        .size(px(REMOVE_SIDE))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::BUTTON))
        .border_color(theme::tint(theme::hex(0xFF_FF_FF), REMOVE_EDGE))
        .bg(shade)
        .child(mark)
        .tooltip(tip("Remove image"))
        .on_click(cx.listener(move |pane, _, window, cx| pane.remove_image(id, window, cx)));
    let name = format!("Image {number}");
    labelled_as(frame().id(("image", id)), Role::Group, name.clone())
        .child(picture(&image.look, cx))
        .child(remove)
        .children(snapshot::control("image", &name, true))
        .into_any_element()
}

impl Attachments {
    pub fn render(
        &self,
        refusal: Option<&str>,
        window: &Window,
        cx: &mut Context<Pane>,
    ) -> Option<AnyElement> {
        let has_tiles = !self.is_empty() || self.is_adding_images();
        let problem = refusal.or(self.problem());
        if !has_tiles && problem.is_none() {
            return None;
        }
        let tiles = has_tiles.then(|| self.tiles(window, cx));
        let problem =
            problem.map(|problem| small(problem.to_string()).text_color(palette().danger_text));
        let strip = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .children(tiles)
            .children(problem);
        Some(strip.into_any_element())
    }

    fn tiles(&self, window: &Window, cx: &mut Context<Pane>) -> Div {
        let scrolls = self.scroll.max_offset().y > px(0.0);
        let mut tiles = Vec::new();
        for (at, image) in self.images().iter().enumerate() {
            tiles.push(tile(at + 1, image, cx));
        }
        let adding = self.is_adding_images().then(|| {
            let line = small(ADDING).text_color(palette().text_dim);
            frame().px(px(space::ITEM_X)).child(line)
        });
        let tiles = labelled_as(div().id("image-tiles"), Role::Group, "Images")
            .flex_none()
            .w_full()
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap(px(space::ITEM_X))
            .when(scrolls, |tiles| tiles.pr(px(scrollbar::HIT_WIDTH)))
            .children(tiles)
            .children(adding);
        let height = px(MAX_HEIGHT).min(window.viewport_size().height / 4.0);
        dialog::body("images", &self.scroll, tiles)
            .w_full()
            .flex_none()
            .max_h(height)
    }
}
