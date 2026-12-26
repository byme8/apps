use std::io::Cursor;
use std::sync::Arc;

use gpui::{
    AnyElement, Context, Image, ImageFormat, ObjectFit, SharedString, div, img, prelude::*, px,
    relative,
};
use image::ImageReader;
use ui_kit_gpui::theme::{palette, radius, space, stroke, text};

use super::card::card;
use super::from_agent::heading;
use crate::harness::names::Names;
use crate::thread::citation::Citation;
use crate::thread::cited_message;
use crate::thread::message::{Picture, Sender};
use crate::ui::pane::Pane;

const PICTURE_MAX_HEIGHT: f32 = 160.0;
const WIDEST: f32 = 0.8;
const HEADING_GAP: f32 = 8.0;
const GONE: &str = "Picture is gone";

pub struct Drawn {
    image: Arc<Image>,
    width: f32,
    height: f32,
}

impl Drawn {
    pub fn new(picture: &Picture) -> Option<Self> {
        let format = ImageFormat::from_mime_type(&picture.mime)?;
        let reader = ImageReader::new(Cursor::new(&picture.bytes))
            .with_guessed_format()
            .ok()?;
        let (width, height) = reader.into_dimensions().ok()?;
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        let shown = height.min(PICTURE_MAX_HEIGHT);
        Some(Self {
            image: Arc::new(Image::from_bytes(format, picture.bytes.to_vec())),
            width: width * shown / height,
            height: shown,
        })
    }

    fn render(&self) -> AnyElement {
        img(self.image.clone())
            .object_fit(ObjectFit::Contain)
            .w(px(self.width))
            .h(px(self.height))
            .max_w_full()
            .rounded(px(radius::BUTTON))
            .into_any_element()
    }

    pub fn thumbnail(&self, side: f32) -> AnyElement {
        img(self.image.clone())
            .object_fit(ObjectFit::Cover)
            .size(px(side))
            .rounded(px(radius::BUTTON - stroke::HAIRLINE))
            .into_any_element()
    }
}

fn gone() -> AnyElement {
    let p = palette();
    div()
        .px(px(space::INSET_PAD))
        .py(px(space::ITEM_Y))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(p.line)
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text_dim)
        .child(GONE)
        .into_any_element()
}

pub struct Sent {
    pictures: Vec<Option<Drawn>>,
    citations: Vec<Citation>,
    text: SharedString,
    from: Option<Sender>,
}

impl Sent {
    pub fn new(message: &str, pictures: &[Option<Picture>], from: Option<Sender>) -> Self {
        let drawn = |picture: &Option<Picture>| picture.as_ref().and_then(Drawn::new);
        let parsed = cited_message::parse(message);
        let (citations, text) = parsed.unwrap_or_else(|| (Vec::new(), message.to_string()));
        Self {
            pictures: pictures.iter().map(drawn).collect(),
            citations,
            text: text.trim_end().to_string().into(),
            from,
        }
    }

    fn row_of_pictures(&self) -> Option<AnyElement> {
        (!self.pictures.is_empty()).then(|| {
            div()
                .min_w_0()
                .flex()
                .flex_wrap()
                .gap(px(space::ITEM_X))
                .children(self.pictures.iter().map(|picture| match picture {
                    Some(drawn) => drawn.render(),
                    None => gone(),
                }))
                .into_any_element()
        })
    }

    pub fn render(&self, at: usize, names: &Names, cx: &mut Context<Pane>) -> AnyElement {
        let p = palette();
        let citations = self.citations.iter().enumerate().map(|(i, citation)| {
            let comment = (!citation.comment.is_empty()).then(|| {
                div()
                    .w_full()
                    .min_w_0()
                    .line_height(px(text::LINE_READING))
                    .child(citation.comment.clone())
                    .into_any_element()
            });
            let id = SharedString::from(format!("sent-{at}-citation-{i}"));
            card(id, i + 1, citation, comment, cx)
        });
        let alone = self.citations.is_empty() && self.pictures.is_empty();
        let shown = !self.text.is_empty() || alone;
        let bubble = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .p(px(space::INSET_PAD))
            .rounded(px(radius::COMPOSER))
            .text_size(px(text::READING))
            .line_height(px(text::LINE_READING))
            .text_color(p.text)
            .children(self.row_of_pictures())
            .children(citations)
            .when(shown, |d| d.child(div().min_w_0().child(self.text.clone())));
        let line = div().w_full().min_w_0().flex();
        let Some(sender) = &self.from else {
            let bubble = bubble.max_w(relative(WIDEST)).bg(p.raised);
            return line.justify_end().child(bubble).into_any_element();
        };
        let heading = heading(at, sender, names, cx);
        let message = div()
            .min_w_0()
            .max_w(relative(WIDEST))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(HEADING_GAP))
            .child(heading)
            .child(bubble.max_w_full().border_1().border_color(p.line));
        line.child(message).into_any_element()
    }
}
