import { command, edit, failing, notShown, onPath, plain, read } from "../../script/cards";
import { answeredContent, choice, pickOne, questionCard } from "../../script/questions";
import type { Card, Scenario } from "../../script/step";
import { say, use } from "../../script/steps";
import { FIXED_LIST, LIST, LIST_PATH } from "./files";

const LAYOUT = pickOne({
  header: "Layout",
  text: "Which layout should the window use?",
  choices: [choice("Columns", "Side by side"), choice("Rows", "One above the other")],
});

const REMOVE = plain(
  { kind: "delete", title: "Delete src/list/old.rs", fields: { path: "src/list/old.rs" } },
  "The file is deleted.",
);

const MOVE = plain(
  {
    kind: "move",
    title: "Move src/row.rs to src/list/row.rs",
    fields: { from: "src/row.rs", to: "src/list/row.rs" },
  },
  "The file is moved.",
);

const SEARCH = plain(
  { kind: "search", title: "Search for \u201Cheights\u201D", fields: { pattern: "heights" } },
  "src/list/scroll.rs:7:    heights: Vec<f32>,\nsrc/list/scroll.rs:14:        let heights = rows",
);

const HELPER = plain(
  { kind: "think", title: "Find every list in the project", fields: { agent: "Explore" } },
  "There are three lists: the threads, the replies and the files.",
);

const FETCH = plain(
  {
    kind: "fetch",
    title: "Fetch https://example.com/lists/heights",
    fields: { url: "https://example.com/lists/heights" },
  },
  "The page explains how a list estimates the height of a row.",
);

const PLANNING = plain({ kind: "switchMode", title: "Start planning", fields: {} });

const ISSUES = plain(
  { kind: "other", title: "list_issues (tracker)", fields: { state: "open", limit: 2 } },
  "#41 The list jumps after a resize\n#38 The first row is cut off",
);

const FAILED = plain(
  { kind: "read", title: "Read src/list/none.rs", fields: { file_path: "src/list/none.rs" } },
  "The file does not exist.",
);

const cards: Card[] = [
  read(LIST_PATH, LIST),
  edit(LIST_PATH, LIST, FIXED_LIST),
  onPath(REMOVE, "src/list/old.rs"),
  onPath(MOVE, "src/row.rs"),
  SEARCH,
  command("ls src/list", "List the folder", "mod.rs\nscroll.rs"),
  HELPER,
  FETCH,
  PLANNING,
  { ...questionCard([LAYOUT]), after: [answeredContent([LAYOUT], ["Columns"])] },
  notShown(ISSUES, "image"),
  onPath(failing(FAILED), "src/list/none.rs"),
];

export const tools: Scenario = {
  name: "tools",
  about: "One card of every kind, without asking",
  steps: [say("One card of every kind:"), ...cards.map(use), say("Those were all of them.")],
};
