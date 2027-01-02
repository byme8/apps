use pulldown_cmark::{Alignment, CodeBlockKind, Event, Options, Parser, Tag};

use super::inline::is_inline;
use super::{Align, Block, Item, Span, Style};

pub struct Top {
    pub before: usize,
    pub at: usize,
}

pub struct Cursor<'a> {
    events: Vec<(Event<'a>, usize)>,
    at: usize,
}

fn language(kind: &CodeBlockKind) -> Option<String> {
    match kind {
        CodeBlockKind::Fenced(info) => info.split_whitespace().next().map(str::to_owned),
        CodeBlockKind::Indented => None,
    }
}

fn align(alignment: Alignment) -> Align {
    match alignment {
        Alignment::Center => Align::Center,
        Alignment::Right => Align::End,
        Alignment::Left | Alignment::None => Align::Start,
    }
}

impl<'a> Cursor<'a> {
    pub fn new(text: &'a str) -> Self {
        let options =
            Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
        let events = Parser::new_ext(text, options)
            .into_offset_iter()
            .map(|(event, range)| (event, range.start))
            .collect();
        Self { events, at: 0 }
    }

    pub fn all(mut self) -> (Vec<Block>, Vec<Top>) {
        let mut blocks = Vec::new();
        let mut tops = Vec::new();
        while let Some(&(_, at)) = self.events.get(self.at) {
            tops.push(Top {
                before: blocks.len(),
                at,
            });
            let from = self.at;
            self.one(&mut blocks);
            self.at = self.at.max(from + 1);
        }
        (blocks, tops)
    }

    pub fn peek(&self) -> Option<&Event<'a>> {
        self.events.get(self.at).map(|(event, _)| event)
    }

    pub fn take(&mut self) -> Option<Event<'a>> {
        let event = self.peek().cloned();
        self.at += 1;
        event
    }

    fn close(&mut self) {
        if matches!(self.peek(), Some(Event::End(_))) {
            self.at += 1;
        }
    }

    fn until_end(&mut self) -> Vec<Block> {
        let mut blocks = Vec::new();
        while let Some(event) = self.peek() {
            if matches!(event, Event::End(_)) {
                self.at += 1;
                break;
            }
            self.one(&mut blocks);
        }
        blocks
    }

    fn one(&mut self, out: &mut Vec<Block>) {
        match self.peek() {
            Some(Event::Rule) => {
                self.at += 1;
                out.push(Block::Rule);
            }
            Some(Event::Start(tag)) if !is_inline(tag) => {
                let tag = tag.clone();
                self.at += 1;
                self.block(tag, out);
            }
            _ => {
                let spans = self.inline();
                if !spans.is_empty() {
                    out.push(Block::Paragraph { spans });
                }
            }
        }
    }

    fn block(&mut self, tag: Tag<'a>, out: &mut Vec<Block>) {
        match tag {
            Tag::Paragraph => {
                let spans = self.inline();
                self.close();
                out.push(Block::Paragraph { spans });
            }
            Tag::Heading { level, .. } => {
                let spans = self.inline();
                self.close();
                out.push(Block::Heading {
                    level: level as u8,
                    spans,
                });
            }
            Tag::BlockQuote(_) => out.push(Block::Quote {
                blocks: self.until_end(),
            }),
            Tag::CodeBlock(kind) => out.push(Block::Code {
                text: self.raw(),
                language: language(&kind),
            }),
            Tag::HtmlBlock => out.push(Block::Paragraph {
                spans: vec![Span {
                    text: self.raw(),
                    style: Style::default(),
                    link: None,
                }],
            }),
            Tag::List(start) => out.push(Block::Listing {
                start,
                items: self.items(),
            }),
            Tag::Table(aligns) => out.push(self.table(aligns)),
            _ => out.extend(self.until_end()),
        }
    }

    fn raw(&mut self) -> String {
        let mut text = String::new();
        while let Some(event) = self.take() {
            match event {
                Event::End(_) => break,
                Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) | Event::Code(t) => {
                    text.push_str(&t);
                }
                _ => {}
            }
        }
        text.truncate(text.trim_end_matches('\n').len());
        text
    }

    fn task(&mut self) -> Option<bool> {
        let is_loose = matches!(self.peek(), Some(Event::Start(Tag::Paragraph)));
        let at = self.at + usize::from(is_loose);
        let Some((Event::TaskListMarker(is_done), _)) = self.events.get(at) else {
            return None;
        };
        let is_done = *is_done;
        self.events.remove(at);
        Some(is_done)
    }

    fn items(&mut self) -> Vec<Item> {
        let mut items = Vec::new();
        while let Some(Event::Start(Tag::Item)) = self.take() {
            items.push(Item {
                task: self.task(),
                blocks: self.until_end(),
            });
        }
        items
    }

    fn table(&mut self, aligns: Vec<Alignment>) -> Block {
        let mut head = Vec::new();
        let mut rows = Vec::new();
        while let Some(event) = self.take() {
            match event {
                Event::Start(Tag::TableHead) => head = self.cells(),
                Event::Start(Tag::TableRow) => rows.push(self.cells()),
                _ => break,
            }
        }
        Block::Table {
            aligns: aligns.into_iter().map(align).collect(),
            head,
            rows,
        }
    }

    fn cells(&mut self) -> Vec<Vec<Span>> {
        let mut cells = Vec::new();
        while let Some(Event::Start(Tag::TableCell)) = self.take() {
            cells.push(self.inline());
            self.close();
        }
        cells
    }
}
