use pulldown_cmark::{Event, Tag, TagEnd};

use crate::markdown::{Cursor, Inline, Span, Style};

pub(crate) fn inline_tag(tag: &Tag) -> bool {
    matches!(
        tag,
        Tag::Emphasis
            | Tag::Strong
            | Tag::Strikethrough
            | Tag::Link { .. }
            | Tag::Image { .. }
            | Tag::Superscript
            | Tag::Subscript
    )
}

fn inline_end(end: &TagEnd) -> bool {
    matches!(
        end,
        TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Link
            | TagEnd::Image
            | TagEnd::Superscript
            | TagEnd::Subscript
    )
}

fn push(runs: &mut Inline, text: &str, style: Style, link: &Option<String>) {
    if text.is_empty() {
        return;
    }
    match runs.last_mut() {
        Some(last) if last.style == style && last.link == *link => last.text.push_str(text),
        _ => runs.push(Span {
            text: text.to_string(),
            style,
            link: link.clone(),
        }),
    }
}

impl Cursor<'_> {
    pub(crate) fn inline(&mut self) -> Inline {
        let mut runs = Inline::new();
        let mut style = Style::default();
        let mut link = None;
        loop {
            match self.peek() {
                None | Some(Event::Rule) => break,
                Some(Event::Start(tag)) if !inline_tag(tag) => break,
                Some(Event::End(end)) if !inline_end(end) => break,
                _ => {}
            }
            match self.next().expect("peeked") {
                Event::Start(Tag::Emphasis) => style.italic = true,
                Event::End(TagEnd::Emphasis) => style.italic = false,
                Event::Start(Tag::Strong) => style.bold = true,
                Event::End(TagEnd::Strong) => style.bold = false,
                Event::Start(Tag::Strikethrough) => style.strike = true,
                Event::End(TagEnd::Strikethrough) => style.strike = false,
                Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.to_string()),
                Event::End(TagEnd::Link) => link = None,
                Event::Code(t) => push(
                    &mut runs,
                    &t,
                    Style {
                        code: true,
                        ..style
                    },
                    &link,
                ),
                Event::SoftBreak => push(&mut runs, " ", style, &link),
                Event::HardBreak => push(&mut runs, "\n", style, &link),
                Event::TaskListMarker(done) => {
                    push(&mut runs, if done { "[x] " } else { "[ ] " }, style, &link)
                }
                Event::Text(t)
                | Event::Html(t)
                | Event::InlineHtml(t)
                | Event::InlineMath(t)
                | Event::DisplayMath(t)
                | Event::FootnoteReference(t) => push(&mut runs, &t, style, &link),
                _ => {}
            }
        }
        runs
    }
}
