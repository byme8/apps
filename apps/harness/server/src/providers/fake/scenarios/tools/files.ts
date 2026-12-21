import { dedentFile } from "../../script/text";

export const LIST_PATH = "src/list/scroll.rs";

export const LIST = dedentFile(`
  use std::ops::Range;

  use crate::row::Row;

  pub struct List {
      rows: Vec<Row>,
      heights: Vec<f32>,
      width: f32,
      offset: f32,
  }

  impl List {
      pub fn new(rows: Vec<Row>, width: f32) -> Self {
          let heights = rows.iter().map(|row| row.measure(width)).collect();
          Self {
              rows,
              heights,
              width,
              offset: 0.0,
          }
      }

      pub fn resize(&mut self, width: f32) {
          self.width = width;
      }

      pub fn scroll_by(&mut self, delta: f32) {
          self.offset = (self.offset + delta).max(0.0);
      }

      pub fn visible(&self, height: f32) -> Range<usize> {
          let mut top = 0.0;
          let mut first = 0;
          while first < self.heights.len() && top + self.heights[first] < self.offset {
              top += self.heights[first];
              first += 1;
          }
          let mut last = first;
          while last < self.heights.len() && top < self.offset + height {
              top += self.heights[last];
              last += 1;
          }
          first..last
      }
  }
`);

export const FIXED_LIST = LIST.replace(
  "        self.width = width;\n    }\n\n    pub fn scroll_by",
  [
    "        if self.width == width {",
    "            return;",
    "        }",
    "        self.width = width;",
    "        self.heights = self.rows.iter().map(|row| row.measure(width)).collect();",
    "    }",
    "",
    "    pub fn scroll_by",
  ].join("\n"),
);

export const NOTES_PATH = "docs/list.md";

export const NOTES = dedentFile(`
  # The list

  The list draws only the rows in view. It keeps the height of every row.

  - \`resize\` measures the rows again when the width has changed.
  - \`scroll_by\` moves the view and never above the first row.
  - \`visible\` gives the rows to draw.
`);
