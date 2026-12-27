use std::io::Cursor;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, Entity, Image, ImageFormat, ObjectFit, SharedString, div, img,
    prelude::*, px, relative,
};
use image::ImageReader;
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::theme::{palette, radius, space, stroke, text};

use super::card::card;
use super::from_agent::heading;
use crate::harness::names::Names;
use crate::thread::citation::Citation;
use crate::thread::cited_message;
use crate::thread::message::{Picture, Sender};
use crate::ui::pane::Pane;
use crate::ui::selectable::selectable;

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

struct Cited {
    citation: Citation,
    quote: Entity<MarkdownText>,
    comment: Option<Entity<MarkdownText>>,
}

impl Cited {
    fn new(citation: Citation, cx: &mut Context<Pane>) -> Self {
        let comment = &citation.comment;
        Self {
            quote: selectable("Quote", &citation.quote, cx),
            comment: (!comment.is_empty()).then(|| selectable("Comment", comment, cx)),
            citation,
        }
    }
}

pub struct Sent {
    pictures: Vec<Option<Drawn>>,
    citations: Vec<Cited>,
    text: Option<Entity<MarkdownText>>,
    from: Option<Sender>,
}

impl Sent {
    pub fn new(
        message: &str,
        pictures: &[Option<Picture>],
        from: Option<Sender>,
        cx: &mut Context<Pane>,
    ) -> Self {
        let drawn = |picture: &Option<Picture>| picture.as_ref().and_then(Drawn::new);
        let parsed = cited_message::parse(message);
        let (citations, text) = parsed.unwrap_or_else(|| (Vec::new(), message.to_string()));
        let text = text.trim_end();
        let alone = citations.is_empty() && pictures.is_empty();
        let shown = !text.is_empty() || alone;
        let citations = citations.into_iter();
        Self {
            pictures: pictures.iter().map(drawn).collect(),
            citations: citations.map(|cited| Cited::new(cited, cx)).collect(),
            text: shown.then(|| selectable("Message", text, cx)),
            from,
        }
    }

    pub fn texts(&self) -> impl Iterator<Item = &Entity<MarkdownText>> {
        let cited = self.citations.iter();
        let cited = cited.flat_map(|cited| std::iter::once(&cited.quote).chain(&cited.comment));
        cited.chain(&self.text)
    }

    pub fn keep_texts_of(&mut self, old: &mut Self, cx: &App) {
        let shown = |sent: &Self| -> Vec<SharedString> {
            let texts = sent.texts();
            texts.map(|text| text.read(cx).text().clone()).collect()
        };
        if shown(self) == shown(old) {
            std::mem::swap(&mut self.citations, &mut old.citations);
            std::mem::swap(&mut self.text, &mut old.text);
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
        let citations = self.citations.iter().enumerate().map(|(i, cited)| {
            let comment = cited.comment.clone().map(|comment| {
                div()
                    .w_full()
                    .min_w_0()
                    .line_height(px(text::LINE_READING))
                    .child(comment)
                    .into_any_element()
            });
            let id = SharedString::from(format!("sent-{at}-citation-{i}"));
            card(id, i + 1, &cited.citation, cited.quote.clone(), comment, cx)
        });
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
            .children(self.text.clone().map(|text| div().min_w_0().child(text)));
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
