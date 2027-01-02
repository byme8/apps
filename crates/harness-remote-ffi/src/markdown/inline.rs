use std::ops::Range;

use pulldown_cmark::{Event, Tag, TagEnd};

use super::cursor::Cursor;
use super::{Span, Style};

type Inline = Vec<Span>;

const WEB_SCHEMES: [&str; 2] = ["http://", "https://"];
const NEVER_IN_ADDRESS: &str = "<>\"`";
const SENTENCE_END: &str = ".,:;!?'*_~\u{2026}\u{2019}\u{201D}\u{BB}";

pub fn is_inline(tag: &Tag) -> bool {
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

fn is_inline_end(end: &TagEnd) -> bool {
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

fn without_sentence_end(address: &str) -> &str {
    let mut kept = address;
    while let Some(last) = kept.chars().next_back() {
        let opening = match last {
            ')' => Some('('),
            ']' => Some('['),
            '}' => Some('{'),
            _ => None,
        };
        let is_sentence_end = match opening {
            Some(opening) => kept.matches(last).count() > kept.matches(opening).count(),
            None => SENTENCE_END.contains(last),
        };
        if !is_sentence_end {
            break;
        }
        kept = &kept[..kept.len() - last.len_utf8()];
    }
    kept
}

fn web_address(text: &str) -> Option<Range<usize>> {
    text.match_indices("http").find_map(|(start, _)| {
        let rest = &text[start..];
        let host = WEB_SCHEMES
            .iter()
            .find_map(|&scheme| rest.strip_prefix(scheme))?;
        let in_word = text[..start].ends_with(|c: char| c.is_ascii_alphanumeric());
        if in_word || !host.starts_with(char::is_alphanumeric) {
            return None;
        }
        let end = rest
            .find(|c: char| c.is_whitespace() || NEVER_IN_ADDRESS.contains(c))
            .unwrap_or(rest.len());
        let address = without_sentence_end(&rest[..end]);
        Some(start..start + address.len())
    })
}

fn link_web_addresses(runs: Inline) -> Inline {
    let mut linked = Inline::with_capacity(runs.len());
    for run in runs {
        if run.style.code || run.link.is_some() {
            linked.push(run);
            continue;
        }
        let mut rest = run.text.as_str();
        while let Some(found) = web_address(rest) {
            let address = &rest[found.clone()];
            push(&mut linked, &rest[..found.start], run.style, &None);
            push(&mut linked, address, run.style, &Some(address.to_string()));
            rest = &rest[found.end..];
        }
        push(&mut linked, rest, run.style, &None);
    }
    linked
}

impl Cursor<'_> {
    pub fn inline(&mut self) -> Inline {
        let mut runs = Inline::new();
        let mut style = Style::default();
        let mut link = None;
        loop {
            match self.peek() {
                None | Some(Event::Rule) => break,
                Some(Event::Start(tag)) if !is_inline(tag) => break,
                Some(Event::End(end)) if !is_inline_end(end) => break,
                _ => {}
            }
            match self.take().expect("peeked") {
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
        link_web_addresses(runs)
    }
}
