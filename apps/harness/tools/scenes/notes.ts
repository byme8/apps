import type { Scene } from "../../../../tools/snapshot";
import type { SeedGroup, Sender } from "./seed";
import { type Kept, type Shown, scene } from "./together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const WHOLE_ANSWER = "1300x1300";
const SMALLEST = "480x360";

const GOAL = `Goal: **no new dependencies**

- Ask before a release.
- Every change has a line in \`CHANGELOG.md\`.`;

const RELEASE: SeedGroup = { id: 8, name: "Release", notes: GOAL, revision: 3 };
const CHECKOUT: SeedGroup = { id: 9, name: "Checkout" };

const PLAN: Thread = {
  id: 1,
  used: { minutes: 3 },
  title: "Plan the release",
  group: RELEASE.id,
};

const PLANNER: Sender = { thread: PLAN.id, title: PLAN.title };
const LOGIN: Thread = { id: 2, used: { hours: 4 }, title: "Fix the login page" };

const EXPORTER: Thread = {
  id: 3,
  used: { minutes: 2 },
  title: "Exporter",
  parent: PLAN.id,
  creator: PLANNER,
};

const THREADS = [PLAN, { ...LOGIN, group: CHECKOUT.id }, EXPORTER];
const KEPT: Kept = { groups: [RELEASE, CHECKOUT], threads: THREADS };

const LEFT: Kept = {
  groups: [RELEASE, CHECKOUT],
  threads: [PLAN, { ...LOGIN, notes_seen: [RELEASE.id, 3] }, EXPORTER],
  open: LOGIN.id,
};

function filled(length: number): Kept {
  const line = "Every part of the release has a thread of its own, and a test.\n";
  const notes = line.repeat(Math.ceil(length / line.length)).slice(0, length - 1);

  return { groups: [{ ...RELEASE, notes: `${notes}.` }, CHECKOUT], threads: THREADS };
}

const NOTE = 'press pressable "Sent the notes of “Release” to Fake agent."';

const MENU = [
  `press thread "${PLAN.title}, Fake agent, harness-demo"`,
  "key home",
  "key shift-f10",
];

const EDITOR = [...MENU, "key down", "key down", "key enter"];
const DELETE = [...MENU, "key end", "key enter"];
const UNSAVED = [...EDITOR, "type  Ask first.", "key escape"];

const FROM_DETAILS = ["key cmd-shift-b", 'press pressable "Notes of “Release”"'];

function both(shown: Shown): Shown[] {
  return [shown, { ...shown, name: `${shown.name}-dark`, isDark: true }];
}

const SHOWN: Shown[] = [
  ...both({ name: "notes-sent", kept: KEPT, message: "context", size: WHOLE_ANSWER }),
  ...both({ name: "notes-opened", kept: KEPT, message: "context", steps: [NOTE] }),
  { name: "notes-ended", kept: LEFT, message: "context" },
  ...both({ name: "notes-editor", kept: KEPT, steps: EDITOR }),
  { name: "notes-editor-small", kept: KEPT, steps: FROM_DETAILS, size: SMALLEST },
  { name: "notes-count", kept: filled(15_200), steps: EDITOR },
  { name: "notes-too-long", kept: filled(16_000), steps: [...EDITOR, "type s"] },
  ...both({ name: "notes-unsaved", kept: KEPT, steps: UNSAVED }),
  { name: "notes-menu", kept: KEPT, steps: MENU },
  ...both({ name: "notes-delete", kept: KEPT, steps: DELETE }),
  ...both({ name: "notes-details", kept: { ...KEPT, open: EXPORTER.id } }),
  { name: "notes-details-none", kept: { ...KEPT, open: LOGIN.id } },
  {
    name: "notes-written",
    kept: KEPT,
    message: "notes-write",
    steps: ['press pressable "Used 2 tools"', 'press pressable "Change the notes of “Release”"'],
    size: WHOLE_ANSWER,
  },
  {
    name: "notes-refused",
    kept: KEPT,
    message: "notes-old",
    steps: ['press pressable "Change the notes of “Release”"'],
  },
];

export const notesScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
