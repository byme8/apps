use gpui::{
    AnyElement, App, ElementId, FontStyle, FontWeight, InteractiveText, Rgba, SharedString,
    StrikethroughStyle, StyledText, TextRun, div, font, prelude::*, px,
};

use crate::diff_view::mono_family;
use crate::markdown::{Block, Inline};
use crate::theme::{self, palette, space, stroke, text};

pub const READING_WIDTH: f32 = 760.0;
pub const LINK_SCHEMES: &[&str] = &["http://", "https://", "mailto:"];

pub fn open_link(url: &str, cx: &mut App) {
    if LINK_SCHEMES.iter().any(|s| url.starts_with(s)) {
        cx.open_url(url);
    }
}

pub fn markdown_view(id: impl Into<ElementId>, blocks: &[Block], cx: &App) -> AnyElement {
    let p = palette();
    let mut paint = Paint {
        body: theme::fonts(cx).body.clone(),
        mono: mono_family(cx),
        color: p.text,
        depth: 0,
        next: 0,
    };
    let page = div()
        .w_full()
        .max_w(px(READING_WIDTH))
        .px(px(space::DIALOG_PAD * 2.0))
        .py(px(space::DIALOG_PAD * 1.5))
        .flex()
        .flex_col()
        .gap(px(space::INSET_PAD))
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .text_color(p.text)
        .children(blocks.iter().map(|b| paint.block(b)));
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .overflow_y_scroll()
        .bg(p.canvas)
        .child(page.flex_none())
        .into_any_element()
}

pub(crate) struct Paint {
    pub(crate) body: SharedString,
    pub(crate) mono: SharedString,
    pub(crate) color: Rgba,
    pub(crate) depth: usize,
    next: usize,
}

impl Paint {
    pub(crate) fn id(&mut self, name: &'static str) -> ElementId {
        self.next += 1;
        (name, self.next).into()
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
        let p = palette();
        let mut shown = String::new();
        let mut runs = Vec::with_capacity(spans.len());
        let mut ranges = Vec::new();
        let mut links = Vec::new();
        for span in spans {
            let start = shown.len();
            shown.push_str(&span.text);
            let mut face = font(if span.style.code {
                self.mono.clone()
            } else {
                self.body.clone()
            });
            face.weight = if span.style.bold {
                theme::STRONG
            } else {
                weight
            };
            if span.style.italic {
                face.style = FontStyle::Italic;
            }
            runs.push(TextRun {
                len: span.text.len(),
                font: face,
                color: if span.link.is_some() { p.accent } else { color }.into(),
                background_color: span.style.code.then(|| p.raised.into()),
                underline: None,
                strikethrough: span.style.strike.then(|| StrikethroughStyle {
                    thickness: px(stroke::HAIRLINE),
                    color: None,
                }),
            });
            if let Some(url) = &span.link {
                ranges.push(start..shown.len());
                links.push(url.clone());
            }
        }
        if shown.is_empty() {
            return div().into_any_element();
        }
        let styled = StyledText::new(shown).with_runs(runs);
        if ranges.is_empty() {
            return div().w_full().child(styled).into_any_element();
        }
        let interactive = InteractiveText::new(self.id("markdown-link"), styled)
            .on_click(ranges, move |at, _, cx| open_link(&links[at], cx));
        div().w_full().child(interactive).into_any_element()
    }
}
