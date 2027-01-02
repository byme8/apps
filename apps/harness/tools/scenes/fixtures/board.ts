import type { BoardCard, Change } from "../../../web/src/link/types";
import { pictured } from "../../checks/support/pictured";
import type { Scene } from "../../snapshots";

const DAY = 24 * 60 * 60_000;
const WIDE = { width: 1200, height: 800 };
const NARROWEST = { width: 640, height: 800 };
const PHONE = { width: 400, height: 800 };
const ASKED = "I can fix all seven and push them to master. Shall I?";

type Part = Partial<BoardCard> & Pick<BoardCard, "thread" | "column" | "title" | "line">;

function card({ days = 0, ...part }: Part & { days?: number }): BoardCard {
  const canMove = part.column !== "working" && part.label !== "permission";

  return {
    board: null,
    label: null,
    progress: "",
    risk: null,
    folder: "nobs",
    parent: null,
    forkedFrom: null,
    noFork: null,
    used: Date.now() - days * DAY,
    below: [],
    canSettle: canMove,
    asksToSettle: false,
    canMove,
    canBeReady: canMove,
    canStart: part.label === "waiting",
    go: part.column === "ready" ? "Yes, go ahead." : null,
    ...part,
  };
}

const CARDS: BoardCard[] = [
  card({
    thread: 1,
    column: "ready",
    title: "Meshlet rendering",
    line: "Write the spec for stage 1",
    progress: "Not begun",
    folder: "StalkerGlovo",
  }),
  card({
    thread: 2,
    column: "ready",
    title: "Review of the last commit",
    line: "Fix the seven findings and push",
    risk: "Pushes",
    progress: "7 findings",
    days: 6,
  }),
  card({
    thread: 3,
    column: "ready",
    title: "Slow start",
    line: "Harness was closed.",
    go: "Go on.",
  }),
  card({ thread: 4, column: "working", title: "Exporter", line: "Reads the files of version 3" }),
  card({
    thread: 5,
    column: "needsYou",
    label: "decide",
    title: "Baked lighting",
    line: "One light map for each room, or for each floor?",
    progress: "Spec written",
    days: 2,
  }),
  card({
    thread: 6,
    column: "needsYou",
    label: "check",
    title: "Database viewer",
    line: "Open a database of 2 GB and scroll",
    progress: "Stage 1 of 3 is done, 40 characters long",
    folder: "a-folder-with-a-rather-long-name",
    days: 5,
    below: [{ thread: 20, title: "Big files", column: "ready", label: null }],
  }),
  card({
    thread: 7,
    column: "needsYou",
    label: "permission",
    title: "Icons",
    line: "cargo build",
    parent: "Exporter",
  }),
  card({
    thread: 8,
    column: "parked",
    title: "Baked props",
    line: "You stopped it until the paint flow is repaired",
    progress: "61 of 130",
    folder: "StalkerGlovo",
    days: 12,
    below: [
      { thread: 21, title: "The wooden box", column: "needsYou", label: "check" },
      { thread: 22, title: "The road", column: "ready", label: null },
      { thread: 23, title: "Fences", column: "ready", label: null },
    ],
  }),
  card({
    thread: 9,
    column: "parked",
    label: "waiting",
    title: "Release notes",
    line: "Starts after Exporter",
  }),
  card({
    thread: 10,
    column: "done",
    title: "Zoom for images",
    line: "Images open large and zoom",
    days: 1,
  }),
];

const ON: Change[] = [
  { kind: "apparatus", apparatus: { isOn: true, main: 99, blocked: null } },
  { kind: "board", cards: CARDS },
  { kind: "boardGoing", going: { tip: null, ask: { thread: 2, text: ASKED } } },
];

const GROUPED: Change[] = [
  ...ON.filter(({ kind }) => kind !== "board"),
  {
    kind: "board",
    cards: CARDS.map((each) => ({ ...each, board: `p:${each.folder}`, folder: "" })),
  },
  {
    kind: "boardLanes",
    lanes: {
      by: "project",
      lanes: [
        { board: "p:nobs", name: "nobs", isFolded: false },
        { board: "p:StalkerGlovo", name: "StalkerGlovo", isFolded: false },
        {
          board: "p:a-folder-with-a-rather-long-name",
          name: "a-folder-with-a-rather-long-name",
          isFolded: true,
        },
      ],
    },
  },
];

function onBoard(): Scene["look"] {
  return { ...WIDE, ready: "[data-board]" };
}

function batchOf(shown: Change[]): Scene["batch"] {
  const batch = pictured(...shown);

  const changes = batch.changes.map((change): Change => {
    return change.kind === "picture" ? { ...change, scope: null, entries: [] } : change;
  });

  return { ...batch, changes };
}

export const scenes: Scene[] = (["light", "dark"] as const).flatMap((appearance) => {
  const scene = {
    appearance,
    subject: "window" as const,
    batch: batchOf(ON),
    look: onBoard(),
  };

  const end = appearance === "dark" ? "-dark" : "";

  const grouped = { ...scene, batch: batchOf(GROUPED) };
  const narrow = { ...PHONE, ready: "[data-board]" };

  return [
    { ...grouped, name: `stub-board-grouped${end}` },
    { ...grouped, name: `stub-board-grouped-narrow${end}`, look: narrow },
    { ...scene, name: `stub-board-narrow${end}`, look: narrow },
    { ...scene, name: `stub-board-sorted${end}` },
    {
      ...scene,
      name: `stub-board-sorted-narrow${end}`,
      look: { ...NARROWEST, ready: "[data-board]" },
    },
  ];
});
