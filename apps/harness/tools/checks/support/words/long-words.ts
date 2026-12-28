import { scenarios } from "../../../../server/src/providers/fake/scenarios";

const LONG_LINE = [
  "self.rows.iter_mut()",
  "filter(|row| row.is_measured() && !row.is_pinned())",
  "for_each(|row| row.forget_height_and_measure_again_when_it_is_next_drawn());",
].join(".");

export const REPLY = [
  "Why the list jumps",
  "The list keeps a height for each row in src/list/scroll.rs. After a resize the kept heights",
  "are old, and sometimes always wrong. See the guide or https://example.com/lists/heights.",
  "What happens",
  "The window becomes narrower.",
  "The text of a row wraps, and the row becomes taller:",
  "rows in the view are measured again,",
  "rows above it are not.",
  "The list adds up old and new heights.",
  "A height that is kept has to be forgotten when the width changes.",
  "That holds for a cache of any kind.",
  "The change",
  "pub fn resize(&mut self, width: Pixels) {",
  "if self.width != width { self.width = width; self.heights.clear();",
  LONG_LINE,
  "} }",
  "Rows Before After Note",
  "100 0.4 ms 0.5 ms",
  "10 000 38 ms 0.6 ms measured when drawn",
  "1 000 000 4 100 ms 0.6 ms forget_height",
  "Forget the heights after a resize",
  "Keep the first row of the view in its place",
  "Run this to try it:",
  "cargo run --example list -- --rows 10000",
];

export const THOUGHTS = [
  "The user says that the list jumps. That happens when a row gets a height other than the one",
  "that was estimated for it.",
  "There are two places where a height is kept: the list itself and the cache of the rows. If",
  "only one of them is cleared after a resize, the two disagree and the list jumps by the",
  "difference.",
  "The list and the cache of its rows disagree after a resize.",
  "Clearing both is enough. Measuring every row again would be slow in a long list.",
  "I clear both in the same place, so that they cannot differ again.",
];

export const HELP = [
  "I am a fake agent and play scenarios. Send the name of one, for example edit, edit slow or",
  "questions fast yes. In a message of several lines or with citations, the last line counts.",
  "Scenario What it shows",
  ...scenarios.map(({ name, about }) => `${name} ${about.replaceAll("`", "")}`),
  "Options, in any order after the name:",
  "slow, real or fast: the speed. fast has no waits. HARNESS_FAKE_SPEED sets the usual one,",
  "which is now fast.",
  "@3: stop after three steps and hold the turn open until you press Stop.",
  "yes or no: answer every request in advance, so that the scenario does not wait.",
];

export const WIDTHS = [
  "Measure again Exact at once, and slower in a long list.",
  "Estimate Fast, and the scroll bar moves a little while you scroll.",
];

export const LAYOUTS = [
  "Columns Side by side, which needs a wide window.",
  "+-----------+----------------------+-----------+",
  "| threads   | conversation         | details   |",
  "|           |                      |           |",
  "+-----------+----------------------+-----------+",
  "Rows One above the other, which fits a narrow window.",
  "+----------------------------------------------+",
  "| threads                                      |",
  "+----------------------------------------------+",
  "| conversation                                 |",
  "+----------------------------------------------+",
];
