import type {
  Change,
  Entry,
  GroupItem,
  ListEntry,
  Mark,
  NotesDialog,
  Placed,
  ThreadItem,
} from "../../src/link/types";
import { PLACED } from "../fixtures";
import { said } from "../scenes";

type Thread = Partial<Omit<ThreadItem, "placed">> & { id: number; placed?: Partial<Placed> };

const USED = 1_766_800_000_000;
const ACTIVE: Mark[] = ["working", "asking", "waiting"];
const NOTED = "Goal: **no new dependencies**\n\n- Ask before a release.\n- Friday, not Monday.";

export function threadEntry({ id, placed, ...more }: Thread): ListEntry {
  const { mark = "none", isDraft = false } = more;
  const canSettle = !isDraft && !ACTIVE.includes(mark);

  const item: ThreadItem = {
    id,
    title: `Thread ${id}`,
    folder: null,
    agent: "Fake agent",
    used: USED,
    isDraft,
    mark,
    unavailable: null,
    hasSession: !isDraft,
    hasUnsent: false,
    asksBeforeRemoval: false,
    level: 0,
    groupName: null,
    ...more,
    placed: { ...PLACED, canSettle, ...placed },
  };

  return { key: `t:${id}`, item: { kind: "thread", ...item } };
}

export function groupEntry(more: Partial<GroupItem> & { group: number }): ListEntry {
  const flags = { isCollapsed: false, hasNotes: false, isFirst: false, isLast: false };
  const item: GroupItem = { name: "Release", count: 0, mark: "none", ...flags, ...more };

  return { key: `g:${item.group}`, item: { kind: "group", ...item } };
}

export function folderEntry(path: string, count: number): ListEntry {
  const name = path.split("/").at(-1) ?? "";
  const about = { name, tooltip: path, folder: path, count } as const;

  return {
    key: `f:${path}`,
    item: { kind: "section", ...about, isCollapsed: false, mark: "none" },
  };
}

const inRelease = (parent: number | null, below = 0): Partial<Placed> => {
  return { group: 1, parent, below, asksToSettle: below > 0 };
};

const TREE: ListEntry[] = [
  groupEntry({ group: 1, count: 6, isFirst: true, hasNotes: true }),
  threadEntry({ id: 1, title: "Plan the release", placed: inRelease(null, 5) }),
  threadEntry({ id: 2, title: "Release notes", level: 1, placed: inRelease(1, 1) }),
  threadEntry({ id: 3, title: "Round the prices", level: 2, placed: inRelease(2) }),
  threadEntry({ id: 4, title: "Exporter", level: 1, mark: "working", placed: inRelease(1, 2) }),
  threadEntry({ id: 5, title: "Widths", level: 2, mark: "waiting", placed: inRelease(4, 1) }),
  threadEntry({ id: 6, title: "Columns", level: 3, mark: "held", placed: inRelease(5) }),
  groupEntry({ group: 2, name: "Checkout", count: 3, isCollapsed: true, mark: "failed" }),
  groupEntry({ group: 3, name: "Later", isLast: true }),
  folderEntry("/list", 2),
  threadEntry({
    id: 7,
    title: "Replace the icons",
    mark: "finished",
    placed: { below: 4, isFolded: true },
  }),
  threadEntry({ id: 8, title: "New thread", isDraft: true }),
];

const SETTLED: ListEntry[] = ["Plan the release", "Exporter", "Fix the login page"].map(
  (title, at) => {
    const placed = { isSettled: true, canSettle: false };

    return threadEntry({
      id: at + 1,
      title,
      folder: "list",
      groupName: at < 2 ? "Release" : null,
      placed,
    });
  },
);

const FOUND = [
  groupEntry({ group: 1, count: 1 }),
  threadEntry({ id: 6, title: "Columns", mark: "held", placed: inRelease(5) }),
  folderEntry("/list", 1),
  threadEntry({ id: 7, title: "Replace the icons in every column", mark: "finished" }),
];

const NOTES: NotesDialog = {
  number: 1,
  group: 1,
  name: "Release",
  text: NOTED,
  put: 1,
  theirs: null,
  isGone: false,
  isLeaving: false,
  canSave: true,
};

const FROM_AGENT: Entry = {
  key: 1,
  row: {
    ...said("The exporter is done.\n\nThe tests pass on my side.", "user"),
    from: { thread: 2, title: "Exporter", isThere: true },
  } as Entry["row"],
};

const FROM_GONE: Entry = {
  key: 4,
  row: {
    ...said("I wrote this before I was removed.", "user"),
    from: { thread: 9, title: "Round the prices", isThere: false },
  } as Entry["row"],
};

const SENT = "Sent the notes of “Release” to Fake agent.";
const ENDED = "Told Fake agent that the earlier group notes no longer count.";
const items = (listed: ListEntry[]): Change => ({ kind: "list", isListed: true, items: listed });

const finding = (settled: number, isSettled: boolean, search: string): Change => {
  return { kind: "finding", finding: { settled, isSettled, search } };
};

const notes = (more: Partial<NotesDialog>): Change[] => {
  return [items(TREE), { kind: "dialog", dialog: { kind: "notes", ...NOTES, ...more } }];
};

const LISTED = [
  { title: "Release notes", folder: "list", state: null },
  { title: "Round the prices", folder: "list", state: "settled" },
  { title: "Exporter", folder: "list", state: "working, unsent text" },
];

const ASKED = {
  kind: "confirm",
  number: 1,
  title: "Settle this thread?",
  about: "Plan the release — list",
  sentences: [
    "3 threads below it stay if you settle only this one.",
    "Settled threads are kept behind “Settled”. Working ones stay here.",
  ],
  listed: LISTED,
  confirm: "Settle 3",
  onlyThis: "Settle only this one",
  isDestructive: false,
} as const;

const OFFERED = Array.from({ length: 30 }, (_, at) => {
  return { thread: at + 1, title: `Thread ${at + 1}`, section: at < 10 ? "Release" : "list" };
});

export const TOGETHER: Record<string, Change[]> = {
  tree: [items(TREE), finding(3, false, "")],
  settled: [items(SETTLED), finding(3, true, "")],
  "settled-none": [items([]), finding(0, true, "")],
  "settled-all": [items([]), finding(3, false, "")],
  search: [items(FOUND), finding(3, false, "colu")],
  "search-none": [items([]), finding(3, false, "nowhere")],
  parents: [
    items(TREE),
    { kind: "dialog", dialog: { kind: "parents", number: 1, offered: OFFERED } },
  ],
  settle: [items(TREE), { kind: "dialog", dialog: { ...ASKED, listed: LISTED } as never }],
  notes: notes({}),
  theirs: notes({
    text: "Goal: ship it",
    theirs: { line: "“Exporter” changed these notes while you were writing:", text: NOTED },
  }),
  gone: notes({ isGone: true, canSave: false }),
  leaving: notes({ isLeaving: true }),
  long: notes({ text: "word ".repeat(3_241), canSave: false }),
  messages: [
    items(TREE),
    {
      kind: "picture",
      scope: { thread: 1, subAgent: null },
      entries: [
        FROM_AGENT,
        { key: 2, row: { kind: "notes", line: SENT, text: NOTED } },
        { key: 3, row: said("Thanks, I go on.") },
        FROM_GONE,
        { key: 5, row: { kind: "notes", line: ENDED, text: "" } },
        { key: 6, row: said("I keep to the plan.") },
      ],
    },
  ],
};
