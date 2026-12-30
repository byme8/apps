import type {
  Ask,
  Body,
  Outcome,
  Part,
  Request,
  Row,
  Shape,
  Standing,
  Trouble,
  Voice,
} from "../src/link/types";

type ToolRow = Extract<Row, { kind: "tool" }>;

export type Scene = {
  rows?: Row[];
  bodies?: Record<number, Body>;
  shape?: Shape;
  standing?: Partial<Standing>;
  composed?: string;
  thread?: number;
};

const PATH = "src/list/scroll.rs";
const COMMAND = "cargo test -p list -- --test-threads=1";
const OLD = "fn resize(&mut self) {}\n";
const NEW = "fn resize(&mut self) {\n    self.measure();\n}\n";

const PATCH = [
  `--- ${PATH}`,
  `+++ ${PATH}`,
  "@@ -1,1 +1,3 @@",
  "-fn resize(&mut self) {}",
  "+fn resize(&mut self) {",
  "+    self.measure();",
  "+}",
  "",
].join("\n");

export function said(text: string, voice: Voice = "agent"): Row {
  return { kind: "text", voice, text, images: [], from: null, cited: [] };
}

export function tool(title: string, outcome: Outcome, more: Partial<ToolRow> = {}): Row {
  const none = { path: null, file: null, counts: null, asks: null, thread: null, opens: null };

  return { kind: "tool", tool: "execute", title, outcome, ...none, ...more };
}

export function body(more: Partial<Body>): Body {
  return { command: null, paths: [], fields: null, parts: [], ...more };
}

function part(text: string, language: string | null = null): Part {
  return { kind: "text", text, language, isCut: false };
}

export const DIFF: Part = {
  kind: "diff",
  path: PATH,
  counts: { added: 3, removed: 1 },
  patch: PATCH,
  sides: { old: OLD, new: NEW },
  isTooLarge: false,
};

export function permission(id: number, entry: number, question: string): Request {
  const choices = [
    { id: "once", name: "Yes", allows: true },
    { id: "always", name: "Yes, and allow all edits during this session", allows: true },
    { id: "no", name: "No", allows: false },
  ];

  return { id, entry, title: "", ask: { kind: "permission", question, choices } };
}

function asking(...several: boolean[]): Request {
  const questions = several.map((isMultiple, at) => ({
    header: isMultiple ? "Parts" : "Layout",
    text: isMultiple ? "Which parts should it show?" : "Which layout should the window use?",
    isMultiple,
    options: ["Columns", "Rows"].map((label) => ({
      label,
      description: "Side by side, or one above the other.",
      preview: at === 0 ? "+----+----+" : null,
    })),
    picked: [],
    isOther: false,
    typed: "",
  }));

  const ask: Ask = { kind: "questions", questions, isReady: false };

  return { id: 1, entry: 1, title: "", ask };
}

function trouble(title: string, more: Partial<Trouble> = {}): Partial<Standing> {
  const words = [{ text: title, isCode: false }];

  return {
    phase: "stopped",
    trouble: { title: words, detail: [], stderr: "", helps: [], ...more },
  };
}

function waits(...requests: Request[]): Partial<Standing> {
  return { phase: "working", inTurn: true, requests };
}

const EDIT = { tool: "edit", path: PATH, counts: { added: 3, removed: 1 } } as const;
const READ = { tool: "read", path: PATH } as const;
const editBody = body({ parts: [DIFF] });
const readBody = body({ parts: [part(OLD, "rust")] });
const commandBody = body({ command: COMMAND, parts: [part("test result: ok. 60 passed")] });
const editAsked = tool("Edit", "running", { ...EDIT, asks: "permission" });
const commandAsked = tool(COMMAND, "running", { asks: "permission" });
const isAsked = tool("Asks a question", "running", { tool: "question", asks: "question" });
const answer = said("## The list\n\n- **one**\n- `two`\n\n```rust\nfn main() {}\n```");
const ofTools = [tool("Read", "done", READ), tool("Edit", "done", EDIT), tool(COMMAND, "done")];
const run = { first: 1, last: 3, text: "Read 1 file, changed 1 file and ran 1 command" } as const;
const FOLDED: Shape = { runs: [{ ...run, tool: "read" }], ends: [] };
const change = (id: number, entry: number) => permission(id, entry, "Allow this change?");

const CRASHED: Partial<Trouble> = {
  detail: [{ text: "The process has ended with the code 134.", isCode: false }],
  stderr: "fatal: the heap is out of memory\n    at read (agent/files.js:118:21)",
};

export const EVERY: Record<string, Scene> = {
  start: {},
  unknown: { rows: [said("What can you do?", "user"), said("I play a few scenarios.")] },
  reply: { rows: [answer], shape: { runs: [], ends: [1] } },
  "reply-code-hover": { rows: [answer], shape: { runs: [], ends: [1] } },
  think: { rows: [said("The list and the cache disagree.", "thought"), said("I clear both.")] },
  background: { rows: [said("Done."), said("The tests have ended too.")] },
  edit: { rows: [editAsked], bodies: { 1: editBody }, standing: waits(change(1, 1)) },
  "edit-no": { rows: [tool("Edit", "declined", EDIT)] },
  create: {
    rows: [tool("Write", "running", { ...EDIT, path: "docs/list.md", asks: "permission" })],
    bodies: { 1: body({ parts: [{ ...DIFF, path: "docs/list.md" }] }) },
    standing: waits(permission(1, 1, "Allow creating this file?")),
  },
  command: {
    rows: [commandAsked],
    bodies: { 1: body({ command: COMMAND }) },
    standing: waits(permission(1, 1, "Allow running this command?")),
  },
  failure: { rows: [tool("cargo check -p list", "failed"), said("It does not compile.")] },
  plan: {
    rows: [
      {
        kind: "plan",
        steps: [
          { text: "Return early", progress: "completed" },
          { text: "Measure again", progress: "inProgress" },
          { text: "Run the tests", progress: "pending" },
        ],
      },
    ],
  },
  tools: { rows: ofTools, shape: FOLDED },
  "tools-open": { rows: ofTools, shape: FOLDED },
  "tools-read": { rows: ofTools, shape: FOLDED, bodies: { 1: readBody } },
  "tools-edit": { rows: ofTools, shape: FOLDED, bodies: { 2: editBody } },
  "tools-command": { rows: ofTools, shape: FOLDED, bodies: { 3: commandBody } },
  permissions: {
    rows: [editAsked, commandAsked],
    bodies: { 1: editBody, 2: body({ command: COMMAND }) },
    standing: waits(change(1, 1), permission(2, 2, "Allow running this command?")),
  },
  question: { rows: [isAsked], standing: waits(asking(false)) },
  questions: { rows: [isAsked], standing: waits(asking(false, true)) },
  "questions-yes": { rows: [tool("Asks a question", "done", { tool: "question" })] },
  withdrawn: { rows: [tool("cargo clean -p list", "withdrawn")] },
  planmode: {
    rows: [tool("Carry out this plan", "running", { tool: "switchMode", asks: "permission" })],
    bodies: { 1: body({ parts: [part("## Stop the list from jumping")] }) },
    standing: waits(permission(1, 1, "Allow switching to another mode?")),
  },
  limit: { rows: [said("In the first version"), said("The reply is cut off.", "note")] },
  refusal: { rows: [said("I cannot help with this."), said("Left out.", "note")] },
  error: { standing: trouble("Fake agent reported an error.") },
  signin: { standing: trouble("Fake agent is not signed in."), composed: "signin" },
  crash: { rows: [said("I start.")], standing: trouble("The agent has ended.", CRASHED) },
  exit: { standing: trouble("The connection to the agent server ended.", CRASHED) },
};
