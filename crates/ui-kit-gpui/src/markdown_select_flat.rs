use std::ops::Range;
use std::rc::Rc;

use gpui::SharedString;

use crate::markdown::{Block, Inline};
use crate::markdown_view_blocks::table_columns;

const LINE: &str = "\n";
const CELL: &str = "\t";

pub(crate) struct Flat {
    pub(crate) text: SharedString,
    pub(crate) runs: Rc<[Range<usize>]>,
}

impl Flat {
    pub(crate) fn of_blocks(blocks: &[Block]) -> Self {
        let mut build = Build::default();
        build.blocks(blocks);
        Self {
            text: build.text.into(),
            runs: build.runs.into(),
        }
    }

    pub(crate) fn plain(text: SharedString) -> Self {
        let whole = 0..text.len();
        Self {
            text,
            runs: Rc::new([whole]),
        }
    }
}

#[derive(Default)]
struct Build {
    text: String,
    runs: Vec<Range<usize>>,
}

impl Build {
    fn run<'a>(&mut self, separator: &str, parts: impl IntoIterator<Item = &'a str>) {
        if !self.runs.is_empty() {
            self.text.push_str(separator);
        }
        let start = self.text.len();
        self.text.extend(parts);
        self.runs.push(start..self.text.len());
    }

    fn inline(&mut self, separator: &str, spans: &Inline) {
        self.run(separator, spans.iter().map(|span| span.text.as_str()));
    }

    fn cells(&mut self, cells: &[Inline], columns: usize) {
        for (c, spans) in cells.iter().take(columns).enumerate() {
            self.inline(if c == 0 { LINE } else { CELL }, spans);
        }
    }

    fn blocks(&mut self, blocks: &[Block]) {
        for block in blocks {
            match block {
                Block::Heading { text, .. } => self.inline(LINE, text),
                Block::Paragraph(spans) => self.inline(LINE, spans),
                Block::List { items, .. } => {
                    for item in items {
                        self.blocks(&item.blocks);
                    }
                }
                Block::Quote(inner) => self.blocks(inner),
                Block::Code(code) => self.run(LINE, [code.as_str()]),
                Block::Table { align, head, rows } => {
                    let columns = table_columns(align, head);
                    self.cells(head, columns);
                    for row in rows {
                        self.cells(row, columns);
                    }
                }
                Block::Rule => {}
            }
        }
    }
}
