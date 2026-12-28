import { LAYOUTS, WIDTHS } from "./long-words";

export type Words = {
  message: string;
  press?: string[];
  hover?: string;
  rows: string[];
  patch?: string[];
  below: string[];
  keys?: string[];
  controls: string[];
};

export const FOLDER = "{folder}";

export const READ = "Read src/list/scroll.rs";
export const EDIT = "Edit src/list/scroll.rs";
export const FILE = `${FOLDER}/src/list/scroll.rs`;
export const TESTS = "cargo test -p list -- --test-threads=1";

export const LOG =
  "git log --oneline --decorate --graph --all --since=2026-01-01 -- src/list docs/list.md";

export const NEEDS = "Needs permission";
const PERMITS = "Fake agent is waiting for your permission";
const ASKS = "Fake agent has a question for you";

export const YES = "Yes";
export const ALL_EDITS = "Yes, and allow all edits during this session";
export const ALL_TESTS = "Yes, and allow Bash(cargo test:*) in this project";
export const NO = "No";
const HINT = "Type your own answer, or leave this blank to use the selected option";
const RETRY = "Press Retry to go on.";
const ALT = process.platform === "darwin" ? "\u2325" : "Alt+";

export const COPY = 'button "Copy the response"';
export const CODE = 'button "Copy the code"';
const STOP = 'button "Stop"';
const EMPTY = 'textbox "Message" (Message Fake agent) = ""';
const SEND = 'button "Send" disabled';

export const AT_REST = [EMPTY, SEND];

export const CHANGED = [
  "if self.width == width {",
  "return;",
  "self.heights = self.rows.iter().map(|row| row.measure(width)).collect();",
];

export const row = (title: string, state = "closed"): string =>
  `row ${JSON.stringify(title)} ${state}`;

const button = (name: string): string => `button ${JSON.stringify(name)}`;

export function said(message: string, rows: string[], controls: string[] = []): Words {
  return { message, rows: [message, ...rows], below: [], controls: [...controls, ...AT_REST] };
}

type Asked = { rows: string[]; controls: string[]; about: string[]; head: string; more?: string };

export function permits(message: string, asked: Asked, choices: string[]): Words {
  const { rows, controls, about, head, more } = asked;
  const pager = more ? ['button "Previous request" disabled', 'button "Next request"'] : [];
  const buttons = [...choices.map(button), EMPTY, STOP, button(PERMITS)];

  return {
    message,
    rows: [message, ...rows],
    below: ["Permission", ...(more ? [more] : []), ...about, ...choices, PERMITS],
    controls: [...controls, `${button(`Permission: ${head}`)} open`, ...pager, ...buttons],
  };
}

type Failed = { said?: string; about: string[]; message?: string };

export function failed(name: string, { said: words, about, message = "" }: Failed): Words {
  const field = `textbox "Message" (Message Fake agent) = ${JSON.stringify(message)}`;

  return {
    message: name,
    rows: words ? [name, words] : [],
    below: [...about, "Retry", RETRY],
    controls: [...(words ? [COPY] : []), button("Retry"), field, SEND],
  };
}

const RUN =
  "Read 1 file, changed 3 files, searched 1 time, ran 1 command, used 4 tools and fetched 1 page";

const IN_RUN = [
  READ,
  EDIT,
  "Delete src/list/old.rs",
  "Move src/row.rs to src/list/row.rs",
  "Search for \u201Cheights\u201D",
  "ls src/list",
  "Find every list in the project",
  "Fetch https://example.com/lists/heights",
  "Start planning",
  "Question: Layout",
  "list_issues (tracker)",
];

export function tools(open?: string, body: string[] = []): Words {
  const rows = IN_RUN.flatMap((title) => [
    title === EDIT ? `${EDIT} +4 -0` : title,
    ...(title === open ? body : []),
  ]);

  const around = (inside: string[]): string[] => [
    "One card of every kind:",
    RUN,
    ...inside,
    "Read src/list/none.rs Failed",
    "Those were all of them.",
  ];

  if (open === undefined) {
    return said("tools", around([]), [row(RUN), row("Read src/list/none.rs"), COPY]);
  }

  const inside = IN_RUN.map((title) => row(title, title === open ? "open" : "closed"));
  const controls = [row(RUN, "open"), ...inside, row("Read src/list/none.rs"), COPY];
  const press = [RUN, ...(open === "" ? [] : [open])];

  return { ...said("tools", around(rows), controls), press };
}

export const EDITED = [EDIT, FILE];
export const NARROWER = "What should happen to the heights when the window becomes narrower?";
export const LAYOUT = "Which layout should the window use?";

export function asks(
  message: string,
  asked: { title: string; text: string; action: string },
): Words {
  const { title, text, action } = asked;
  const field = `textbox ${JSON.stringify(`Your own answer to: ${text}`)} (${HINT}) = ""`;
  const isOne = action === "Submit";
  const header = isOne ? "Width" : "Layout";
  const labels = isOne ? ["Measure again", "Estimate"] : ["Columns", "Rows"];

  return {
    message,
    rows: [message, `${title} Needs an answer`],
    below: [header, ...(isOne ? [] : ["1/2"]), text, ...(isOne ? WIDTHS : LAYOUTS), action, ASKS],
    keys: [`${ALT}1`, `${ALT}2`],
    controls: [
      row(title),
      `${button(`${header}: ${text}`)} open`,
      button("Decline"),
      ...labels.map((label) => `radio ${JSON.stringify(label)} off`),
      field,
      `${button(action)} disabled`,
      STOP,
      button(ASKS),
    ],
  };
}
