use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag};

use crate::markdown_inline::inline_tag;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
    pub link: Option<String>,
}

pub type Inline = Vec<Span>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        text: Inline,
    },
    Paragraph(Inline),
    List {
        start: Option<u64>,
        items: Vec<Item>,
    },
    Quote(Vec<Block>),
    Code {
        text: String,
        language: Option<String>,
    },
    Table {
        align: Vec<Align>,
        head: Vec<Inline>,
        rows: Vec<Vec<Inline>>,
    },
    Rule,
}

pub fn parse(text: &str) -> Vec<Block> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut cursor = Cursor {
        events: Parser::new_ext(text, options).collect(),
        at: 0,
    };
    cursor.blocks()
}

pub(crate) struct Cursor<'a> {
    events: Vec<Event<'a>>,
    at: usize,
}

fn level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn fence_language(kind: &CodeBlockKind) -> Option<String> {
    match kind {
        CodeBlockKind::Fenced(info) => info.split_whitespace().next().map(str::to_owned),
        CodeBlockKind::Indented => None,
    }
}

impl<'a> Cursor<'a> {
    pub(crate) fn peek(&self) -> Option<&Event<'a>> {
        self.events.get(self.at)
    }

    pub(crate) fn next(&mut self) -> Option<Event<'a>> {
        let event = self.events.get(self.at).cloned();
        self.at += 1;
        event
    }

    fn close(&mut self) {
        if matches!(self.peek(), Some(Event::End(_))) {
            self.at += 1;
        }
    }

    fn blocks(&mut self) -> Vec<Block> {
        let mut out = Vec::new();
        while let Some(event) = self.peek() {
            match event {
                Event::End(_) => {
                    self.at += 1;
                    return out;
                }
                Event::Rule => {
                    self.at += 1;
                    out.push(Block::Rule);
                }
                Event::Start(tag) if !inline_tag(tag) => {
                    let Some(Event::Start(tag)) = self.next() else {
                        unreachable!()
                    };
                    self.block(tag, &mut out);
                }
                _ => {
                    let runs = self.inline();
                    if !runs.is_empty() {
                        out.push(Block::Paragraph(runs));
                    }
                }
            }
        }
        out
    }

    fn block(&mut self, tag: Tag<'a>, out: &mut Vec<Block>) {
        match tag {
            Tag::Paragraph => {
                let runs = self.inline();
                self.close();
                out.push(Block::Paragraph(runs));
            }
            Tag::Heading { level: l, .. } => {
                let text = self.inline();
                self.close();
                out.push(Block::Heading {
                    level: level(l),
                    text,
                });
            }
            Tag::BlockQuote(_) => out.push(Block::Quote(self.blocks())),
            Tag::CodeBlock(kind) => out.push(Block::Code {
                text: self.raw(),
                language: fence_language(&kind),
            }),
            Tag::HtmlBlock => {
                let text = self.raw();
                out.push(Block::Paragraph(vec![Span {
                    text,
                    style: Style::default(),
                    link: None,
                }]));
            }
            Tag::List(start) => out.push(Block::List {
                start,
                items: self.items(),
            }),
            Tag::Table(align) => out.push(self.table(align)),
            _ => out.extend(self.blocks()),
        }
    }

    fn raw(&mut self) -> String {
        let mut text = String::new();
        while let Some(event) = self.next() {
            match event {
                Event::End(_) => break,
                Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) | Event::Code(t) => {
                    text.push_str(&t)
                }
                _ => {}
            }
        }
        text.truncate(text.trim_end_matches('\n').len());
        text
    }

    fn items(&mut self) -> Vec<Item> {
        let mut items = Vec::new();
        while let Some(event) = self.next() {
            if !matches!(event, Event::Start(Tag::Item)) {
                break;
            }
            let marker_at = match self.peek() {
                Some(Event::Start(Tag::Paragraph)) => self.at + 1,
                _ => self.at,
            };
            let task = match self.events.get(marker_at) {
                Some(Event::TaskListMarker(done)) => Some(*done),
                _ => None,
            };
            if task.is_some() {
                self.events.remove(marker_at);
            }
            items.push(Item {
                task,
                blocks: self.blocks(),
            });
        }
        items
    }

    fn table(&mut self, align: Vec<Alignment>) -> Block {
        let align = align
            .into_iter()
            .map(|a| match a {
                Alignment::Center => Align::Center,
                Alignment::Right => Align::Right,
                Alignment::Left | Alignment::None => Align::Left,
            })
            .collect();
        let mut head = Vec::new();
        let mut rows = Vec::new();
        while let Some(event) = self.next() {
            match event {
                Event::Start(Tag::TableHead) => head = self.cells(),
                Event::Start(Tag::TableRow) => rows.push(self.cells()),
                _ => break,
            }
        }
        Block::Table { align, head, rows }
    }

    fn cells(&mut self) -> Vec<Inline> {
        let mut cells = Vec::new();
        while let Some(event) = self.next() {
            if !matches!(event, Event::Start(Tag::TableCell)) {
                break;
            }
            cells.push(self.inline());
            self.close();
        }
        cells
    }
}

#[cfg(test)]
#[path = "markdown_tests.rs"]
mod tests;
