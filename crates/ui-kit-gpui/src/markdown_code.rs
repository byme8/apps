use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AppContext, Context, HighlightStyle, SharedString, StyledText, Task, combine_highlights,
};

#[cfg(feature = "highlight")]
use crate::highlight::is_ready;
#[cfg(feature = "highlight")]
use crate::markdown_select::Body;
use crate::markdown_select::MarkdownText;
use crate::markdown_select_flat::Flat;
use crate::syntax::{SyntaxRole, role_styles};
use crate::theme::palette;

#[cfg(feature = "highlight")]
pub(crate) use crate::highlight::Lang as CodeLang;

#[cfg(not(feature = "highlight"))]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct CodeLang;

const AT_ONCE_BYTES: usize = 4 * 1024;
const GROWING_REST: Duration = Duration::from_millis(100);

pub(crate) type Spans = Arc<[(Range<usize>, SyntaxRole)]>;

pub(crate) struct Code {
    pub(crate) run: Range<usize>,
    pub(crate) lang: Option<CodeLang>,
}

#[cfg(feature = "highlight")]
pub(crate) fn fence_language(fence: Option<&str>) -> Option<CodeLang> {
    fence.and_then(CodeLang::from_fence)
}

#[cfg(not(feature = "highlight"))]
pub(crate) fn fence_language(_: Option<&str>) -> Option<CodeLang> {
    None
}

#[cfg(feature = "highlight")]
fn spans_of(lang: CodeLang, text: &str) -> Spans {
    crate::highlight::highlight_text(lang, text).into()
}

#[cfg(not(feature = "highlight"))]
fn spans_of(_: CodeLang, _: &str) -> Spans {
    Spans::default()
}

#[cfg(not(feature = "highlight"))]
fn is_ready(_: CodeLang) -> bool {
    true
}

pub(crate) fn styled_code(
    text: SharedString,
    spans: &[(Range<usize>, SyntaxRole)],
    dimmed: Range<usize>,
    marked: Range<usize>,
) -> StyledText {
    let end = text.len();
    let dim = HighlightStyle::color(palette().text_dim.into());
    let colors = std::iter::once((dimmed, dim))
        .chain(role_styles(spans))
        .map(|(range, style)| (range.start.min(end)..range.end.min(end), style))
        .filter(|(range, _)| !range.is_empty());
    let mark = HighlightStyle {
        background_color: Some(palette().select_text.into()),
        ..Default::default()
    };
    let mark = (!marked.is_empty()).then_some((marked, mark));
    StyledText::new(text).with_highlights(combine_highlights(colors, mark))
}

#[derive(Clone)]
struct Colored {
    lang: CodeLang,
    text: SharedString,
    spans: Spans,
}

impl Colored {
    fn new(lang: CodeLang, text: SharedString) -> Self {
        let spans = spans_of(lang, &text);
        Self { lang, text, spans }
    }

    fn is_of(&self, lang: CodeLang, text: &str) -> bool {
        self.lang == lang && self.text == text
    }

    fn is_close_to(&self, lang: CodeLang, text: &str) -> bool {
        self.lang == lang && (text.starts_with(&*self.text) || self.text.starts_with(text))
    }
}

#[derive(Default)]
pub(crate) struct CodeColors {
    known: Vec<Colored>,
    shown: Vec<Spans>,
    is_fresh: bool,
    coloring: Option<Task<()>>,
}

impl CodeColors {
    pub(crate) fn text_changed(&mut self) {
        self.is_fresh = false;
    }

    fn color(&mut self, flat: &Flat) -> Option<Duration> {
        let mut left = AT_ONCE_BYTES;
        let mut rest = None;
        let mut known = Vec::new();
        let mut shown = Vec::with_capacity(flat.codes.len());
        for code in flat.codes.iter() {
            let Some(lang) = code.lang else {
                shown.push(Spans::default());
                continue;
            };
            let text = &flat.text[code.run.clone()];
            let same = self.known.iter().find(|known| known.is_of(lang, text));
            let colored = if let Some(same) = same {
                same.clone()
            } else if text.len() <= left && is_ready(lang) {
                left -= text.len();
                Colored::new(lang, text.to_string().into())
            } else {
                let grown = self
                    .known
                    .iter()
                    .filter(|known| known.is_close_to(lang, text))
                    .max_by_key(|known| known.text.len());
                let wait = grown.map_or(Duration::ZERO, |_| GROWING_REST);
                rest = Some(rest.map_or(wait, |rest: Duration| rest.min(wait)));
                let Some(grown) = grown else {
                    shown.push(Spans::default());
                    continue;
                };
                grown.clone()
            };
            shown.push(colored.spans.clone());
            known.push(colored);
        }
        self.known = known;
        self.shown = shown;
        self.is_fresh = true;
        rest
    }

    fn uncolored(&self, flat: &Flat) -> Vec<(CodeLang, SharedString)> {
        let codes = flat.codes.iter();
        codes
            .filter_map(|code| Some((code.lang?, &flat.text[code.run.clone()])))
            .filter(|&(lang, text)| !self.known.iter().any(|known| known.is_of(lang, text)))
            .map(|(lang, text)| (lang, text.to_string().into()))
            .collect()
    }
}

#[cfg(feature = "highlight")]
impl MarkdownText {
    pub fn set_code(
        &mut self,
        text: impl Into<SharedString>,
        lang: Option<CodeLang>,
        cx: &mut Context<Self>,
    ) {
        self.replace(Body::Plain, Flat::plain(text.into(), lang), cx);
    }
}

impl MarkdownText {
    pub(crate) fn code_spans(&mut self, cx: &mut Context<Self>) -> Vec<Spans> {
        if !self.colors.is_fresh
            && let Some(rest) = self.colors.color(&self.flat)
            && self.colors.coloring.is_none()
        {
            self.colors.coloring = Some(Self::color_later(rest, cx));
        }
        self.colors.shown.clone()
    }

    fn color_later(rest: Duration, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            if !rest.is_zero() {
                cx.background_executor().timer(rest).await;
            }
            let Ok(codes) = this.update(cx, |this, _| this.colors.uncolored(&this.flat)) else {
                return;
            };
            let color = |(lang, text)| Colored::new(lang, text);
            let colored = cx
                .background_spawn(async move { codes.into_iter().map(color).collect::<Vec<_>>() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.colors.known.extend(colored);
                this.colors.is_fresh = false;
                this.colors.coloring = None;
                cx.notify();
            });
        })
    }
}

#[cfg(all(test, feature = "highlight"))]
#[path = "markdown_code_tests.rs"]
mod tests;
