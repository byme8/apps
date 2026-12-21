import type { Scenario } from "../../script/step";
import { say } from "../../script/steps";

const TEXT = `
  # Why the list jumps

  The list keeps a height for each row in \`src/list/scroll.rs\`. After a **resize** the kept
  heights are *old*, and ~~sometimes~~ always wrong. See [the guide](https://example.com/lists)
  or https://example.com/lists/heights.

  ## What happens

  1. The window becomes narrower.
  2. The text of a row wraps, and the row becomes taller:
     - rows in the view are measured again,
     - rows above it are not.
  3. The list adds up old and new heights.

  > A height that is kept has to be forgotten when the width changes.
  >
  > > That holds for a cache of any kind.

  ### The change
`;

const LONG_LINE = [
  "self.rows.iter_mut()",
  "filter(|row| row.is_measured() && !row.is_pinned())",
  "for_each(|row| row.forget_height_and_measure_again_when_it_is_next_drawn());",
].join(".");

const CODE = `
  \`\`\`rust
  pub fn resize(&mut self, width: Pixels) {
      if self.width != width {
          self.width = width;
          self.heights.clear();
          ${LONG_LINE}
      }
  }
  \`\`\`

  | Rows | Before | After | Note |
  | :--- | ---: | ---: | :---: |
  | 100 | 0.4 ms | 0.5 ms | |
  | 10 000 | 38 ms | 0.6 ms | measured when *drawn* |
  | 1 000 000 | 4 100 ms | 0.6 ms | \`forget_height\` |

  - [x] Forget the heights after a resize
  - [ ] Keep the first row of the view in its place

  ---

  Run this to try it:

  \`\`\`
  cargo run --example list -- --rows 10000
  \`\`\`
`;

export const reply: Scenario = {
  name: "reply",
  about: "Every kind of Markdown: headings, lists, quotes, code with long lines, a table, links",
  steps: [say(TEXT), say(CODE)],
};
