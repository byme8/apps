use std::sync::Arc;

use gpui::{
    AnyElement, App, Div, ElementId, Font, FontStyle, FontWeight, InteractiveText, Rgba,
    SharedString, Stateful, StrikethroughStyle, StyledText, TextRun, TextSystem, div, font,
    prelude::*, px,
};

use crate::diff_view::mono_family;
use crate::markdown::{Block, Inline, Style};
use crate::markdown_select_frame::{Link, Selecting};
use crate::markdown_tones::{body_color, link_color};
use crate::markdown_view_blocks::BLOCK_GAP;
use crate::markdown_view_code::code_backing;
use crate::theme::{self, palette, space, stroke, text};

pub const READING_WIDTH: f32 = 760.0;
pub const LINK_SCHEMES: &[&str] = &["http://", "https://", "mailto:"];

pub fn open_link(url: &str, cx: &mut App) {
    if LINK_SCHEMES.iter().any(|s| url.starts_with(s)) {
        cx.open_url(url);
    }
}

pub fn markdown_blocks(id: impl Into<ElementId>, blocks: &[Block], cx: &App) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .child(flow(blocks, None, cx))
        .into_any_element()
}

pub(crate) fn flow(blocks: &[Block], select: Option<Selecting>, cx: &App) -> Div {
    let mut paint = Paint {
        body: theme::fonts(cx).body.clone(),
        mono: mono_family(cx),
        metrics: cx.text_system().clone(),
        color: body_color(),
        next: 0,
        select,
    };
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(BLOCK_GAP))
        .text_size(px(text::READING))
        .line_height(px(text::LINE_READING))
        .text_color(body_color())
        .children(paint.blocks(blocks))
}

pub fn markdown_view(id: impl Into<ElementId>, blocks: &[Block], cx: &App) -> AnyElement {
    page_frame(div().id(id))
        .child(page(blocks, None, cx))
        .into_any_element()
}

pub(crate) fn page(blocks: &[Block], select: Option<Selecting>, cx: &App) -> Div {
    flow(blocks, select, cx)
        .flex_none()
        .max_w(px(READING_WIDTH))
        .px(px(space::CARD_PAD * 2.0))
        .py(px(space::CARD_PAD * 1.5))
}

pub(crate) fn page_frame(root: Stateful<Div>) -> Stateful<Div> {
    root.flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .overflow_y_scroll()
        .bg(palette().canvas)
}

pub(crate) struct Paint {
    pub(crate) body: SharedString,
    pub(crate) mono: SharedString,
    pub(crate) metrics: Arc<TextSystem>,
    pub(crate) color: Rgba,
    next: usize,
    pub(crate) select: Option<Selecting>,
}

impl Paint {
    pub(crate) fn id(&mut self, name: &'static str) -> ElementId {
        self.next += 1;
        (name, self.next).into()
    }

    pub(crate) fn plain(&mut self, text: &str) -> Vec<AnyElement> {
        let text = SharedString::from(text.to_string());
        match &mut self.select {
            Some(select) => select.plain(text),
            None => vec![text.into_any_element()],
        }
    }

    pub(crate) fn face(&self, style: Style, weight: FontWeight) -> Font {
        let mut face = font(if style.code {
            self.mono.clone()
        } else {
            self.body.clone()
        });
        face.weight = if style.bold { FontWeight::BOLD } else { weight };
        if style.italic {
            face.style = FontStyle::Italic;
        }
        face
    }

    pub(crate) fn inline(&mut self, spans: &Inline, weight: FontWeight) -> AnyElement {
        self.inline_colored(spans, self.color, weight)
    }

    pub(crate) fn inline_colored(
        &mut self,
        spans: &Inline,
        color: Rgba,
        weight: FontWeight,
    ) -> AnyElement {
        let mut shown = String::new();
        let mut runs = Vec::with_capacity(spans.len());
        let mut links = Vec::new();
        let mut codes = Vec::new();
        let run = self.select.as_mut().map(Selecting::next_run);
        for span in spans {
            let start = shown.len();
            shown.push_str(&span.text);
            let ink = if span.link.is_some() {
                link_color()
            } else {
                color
            };
            runs.push(TextRun {
                len: span.text.len(),
                font: self.face(span.style, weight),
                color: ink.into(),
                background_color: None,
                underline: None,
                strikethrough: span.style.strike.then(|| StrikethroughStyle {
                    thickness: px(stroke::HAIRLINE),
                    color: None,
                }),
            });
            if span.style.code {
                codes.push(start..shown.len());
            }
            if let Some(url) = &span.link {
                links.push(Link {
                    range: start..shown.len(),
                    url: url.clone().into(),
                });
            }
        }
        if shown.is_empty() {
            return div().into_any_element();
        }
        if let (Some(select), Some(run)) = (&self.select, run) {
            return select.styled(run, shown, runs, links, codes);
        }
        let styled = StyledText::new(shown).with_runs(runs);
        let text = div()
            .w_full()
            .children(code_backing(styled.layout(), codes));
        if links.is_empty() {
            return text.child(styled).into_any_element();
        }
        let ranges = links.iter().map(|link| link.range.clone()).collect();
        let interactive = InteractiveText::new(self.id("markdown-link"), styled)
            .on_click(ranges, move |at, _, cx| open_link(&links[at].url, cx));
        text.child(interactive).into_any_element()
    }
}
