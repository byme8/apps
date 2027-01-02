import type { Change, Citation, Details, Head, Row } from "../../src/link/types";
import { PLACED } from "../fixtures";
import { body, said, tool } from "../scenes";
import { CHANGE } from "./change";

type SubAgent = Details["subAgents"][number];
type RunState = SubAgent["state"];
type Work = Details["background"][number];

const NOW = Date.now();
const SECOND = 1_000;
const MINUTE = 60 * SECOND;

export const HEAD: Head = {
  thread: 1,
  title: "Why the list jumps",
  folder: "list",
  path: "/Users/someone/work/list",
  isDraft: false,
  hasSession: true,
  asksBeforeRemoval: true,
  unknownAgent: null,
  placed: PLACED,
  place: null,
};

function agent(id: string, name: string, more: Partial<SubAgent> = {}): SubAgent {
  const none = { about: null, ended: null, context: null, doing: null };

  return { id, name, state: "working", started: NOW - 192 * SECOND, ...none, ...more };
}

function ended(state: RunState, lasted: number): Partial<SubAgent> {
  return { state, started: NOW - 10 * MINUTE, ended: NOW - 10 * MINUTE + lasted };
}

const SUB_AGENTS: SubAgent[] = [
  agent("a1", "Find it", {
    about: "Explore",
    context: 16_902,
    doing: "Reads src/list/scroll.rs",
  }),
  agent("a3", "Compare the totals of both lists", { started: NOW - 72 * MINUTE, context: 148_000 }),
  agent("a4", "Count the columns", { ...ended("done", 42 * SECOND), context: 16_100 }),
  agent("a2", "Check it", ended("failed", 192 * SECOND)),
  agent("a5", "Write the notes", { ...ended("stopped", 8 * SECOND), context: 900 }),
];

export const MANY: SubAgent[] = Array.from({ length: 9 }, (_, at) => {
  return agent(`m${at}`, `Part ${at + 1} of the list`, { ...ended("done", at * MINUTE) });
});

function work(id: string, name: string, more: Partial<Work> = {}): Work {
  const none = { command: null, agent: null, ended: null, until: null, isStopping: false };

  return {
    id,
    kind: "command",
    name,
    state: "working",
    started: NOW - 72 * MINUTE,
    ...none,
    ...more,
  };
}

const WORK: Work[] = [
  work("w1", "Serve the preview", { command: "bun run dev" }),
  work("w2", "Errors in the build log", { kind: "monitor", command: "tail -f build.log" }),
  work("w3", "bun tools/dev.ts snapshot", { kind: "process", isStopping: true }),
  work("w4", "Build", ended("done", 42 * SECOND)),
  work("w5", "Run every test", ended("failed", 192 * SECOND)),
  work("w6", "sleep 8", { kind: "process", ...ended("ended", 8 * SECOND) }),
];

export const DETAILS: Details = {
  agent: "fake",
  path: "/Users/someone/work/with/a/long/way/to/the/list",
  startedBy: { thread: 2, title: "Thread finished" },
  notes: { group: 1, name: "Release", hasNotes: true },
  isSettled: true,
  hasSymbols: false,
  pins: [],
  repo: {
    branch: "main",
    files: 2,
    added: 12,
    removed: 3,
    opensGit: true,
    web: { site: "GitHub", url: "https://github.com/example/list", isGithub: true },
  },
  usage: { used: 128_000, size: 200_000, compactsAt: 167_000 },
  subAgents: SUB_AGENTS,
  background: [],
};

export const BARE: Details = {
  agent: "fake",
  path: "/list",
  startedBy: null,
  notes: null,
  isSettled: false,
  hasSymbols: false,
  pins: [],
  repo: null,
  usage: null,
  subAgents: [],
  background: [],
};

const DETACHED = { branch: "Detached at 1a2b3c4", files: 0, added: 0, removed: 0 };

const TOLD: Details = {
  ...BARE,
  startedBy: { thread: null, title: "A thread that is gone" },
  notes: { group: 1, name: "Release", hasNotes: false },
  repo: { ...DETACHED, opensGit: false, web: null },
  usage: { used: 188_000, size: 200_000, compactsAt: null },
  subAgents: MANY,
};

export const CITED: Citation[] = [
  { id: 1, source: "Reply", isCode: false, quote: "I clear both.", comment: "Why both?" },
  { id: 2, source: "scroll.rs:2", isCode: true, quote: "    self.measure();", comment: "" },
];

const CONTEXT: Row = {
  kind: "context",
  line: [
    "Sent 96 earlier entries of this conversation to Fake agent,",
    "58 of them compacted into 2 topics.",
  ].join(" "),
  topics: [
    { title: "The list", entries: "1 to 22", isOne: false, got: "text", text: "- It **jumps**." },
    { title: "The tests", entries: "96", isOne: true, got: "whole", text: "" },
  ],
};

const CLEARED: Row = {
  kind: "context",
  line: "The conversation was cleared here.",
  topics: [],
};

export const REPLY = [
  "The list keeps a height for each row.",
  "After a resize the kept heights are old:",
  "- rows in view are measured again\n- rows above are not",
  "| Rows | Before |\n|---|---|\n| 100 | 0.4 ms |",
].join("\n\n");

function details(shown: Details, isHidden = false): Change[] {
  return [
    { kind: "details", isHidden, details: shown },
    { kind: "head", head: HEAD },
  ];
}

export function subAgent(id: string, ...rows: Row[]): Change {
  const entries = rows.map((row, at) => ({ key: at + 1, row }));

  return { kind: "picture", scope: { thread: 1, subAgent: id }, entries };
}

const RUN = [
  said("Find where the list jumps. Say where it is, and change nothing.", "user"),
  tool("Read src/list/scroll.rs", "done", { tool: "read" }),
  said("The list keeps the heights in `scroll.rs`."),
];

export const REPLIES: Change[] = [
  ...details(BARE),
  {
    kind: "picture",
    scope: { thread: 1, subAgent: null },
    entries: [
      { key: 1, row: said("Why does the list jump?", "user") },
      { key: 2, row: said(REPLY) },
      { key: 3, row: tool("Edit src/list/scroll.rs", "done", { tool: "edit" }) },
      { key: 4, row: said("Done. I clear both.") },
    ],
  },
  { kind: "body", key: 3, body: body({ parts: [CHANGE] }) },
];

function sent(text: string): Row {
  return { kind: "text", voice: "user", text, images: [], from: null, cited: CITED };
}

export const AROUND: Record<string, Change[]> = {
  details: details(DETAILS),
  bare: details(BARE),
  background: details({ ...BARE, background: WORK }),
  told: details(TOLD),
  hidden: details(DETAILS, true),
  "sub-agent": [
    ...details(DETAILS),
    { kind: "run", foot: { hasReported: true, asks: null, request: null } },
    subAgent("a1", ...RUN),
  ],
  "sub-agent-asks": [
    ...details(DETAILS),
    { kind: "run", foot: { hasReported: false, asks: "permission", request: 1 } },
    subAgent("a1", ...RUN),
  ],
  "sub-agent-silent": [
    ...details(DETAILS),
    { kind: "run", foot: { hasReported: false, asks: null, request: null } },
    subAgent("a2", said("Check it.", "user")),
  ],
  citations: [...REPLIES, { kind: "citations", citations: CITED }],
  context: [
    ...details(BARE),
    {
      kind: "picture",
      scope: { thread: 1, subAgent: null },
      entries: [
        { key: 1, row: sent("Go on.") },
        { key: 2, row: CONTEXT },
        { key: 3, row: CLEARED },
        { key: 4, row: sent("") },
      ],
    },
  ],
};
