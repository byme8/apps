import type { Scene } from "../../../../../tools/snapshot";
import type { SeedGroup } from "../seed";
import { type Kept, type Shown, below, scene } from "../together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const SMALLEST_SIDEBAR = 208;
const SMALLEST = "480x360";
const WHOLE_ANSWER = "1300x1300";

const RELEASE: SeedGroup = { id: 8, name: "Release" };

const PLAN: Thread = {
  id: 1,
  used: { minutes: 3 },
  title: "Plan the release",
  group: RELEASE.id,
};

const EXPORTER = below(PLAN, { id: 2, title: "Exporter", hours: 4 });
const COLUMNS = below(EXPORTER, { id: 3, title: "Columns", hours: 3 });
const WIDTHS = below(EXPORTER, { id: 4, title: "Widths", hours: 2 });
const NOTES = below(PLAN, { id: 5, title: "Release notes", hours: 1 });
const LOGIN: Thread = { id: 7, used: { hours: 6 }, title: "Fix the login page" };
const ICONS: Thread = { id: 10, used: { days: 2 }, title: "Replace the icons" };
const ALL = [PLAN, EXPORTER, COLUMNS, WIDTHS, NOTES, LOGIN, ICONS];

function settling(ids: number[], more: Partial<Kept> = {}): Kept {
  return {
    groups: [RELEASE],
    threads: ALL.map((thread) => ({ ...thread, aside: ids.includes(thread.id) })),
    ...more,
  };
}

const NONE = settling([]);
const EXPORTER_OPEN = settling([], { open: EXPORTER.id });
const LOOSE = settling([LOGIN.id, ICONS.id]);
const VIEWED = settling([PLAN.id, EXPORTER.id, LOGIN.id], { open: NOTES.id });
const TEXT = "Use semicolons, please";

const FOR_AGENT: Kept = {
  groups: [RELEASE],
  threads: [PLAN, { ...EXPORTER, unsent: { text: TEXT, queue: [] } }, NOTES, LOGIN],
};

const EVERYTHING: Kept = {
  threads: [LOGIN, ICONS].map((thread) => ({ ...thread, aside: true })),
  open: null,
};

const inRelease = ({ title }: Thread) => `thread "${title}, Fake agent, harness-demo"`;

const settledRow = ({ title }: Thread) =>
  `thread "${title}, Fake agent, harness-demo${title === LOGIN.title ? "" : ", Release"}"`;

const MENU = [`press ${inRelease(EXPORTER)}`, "key shift-f10"];
const PICK_SETTLE = ["key down", "key down", "key down", "key down", "key down", "key enter"];
const ASK = [...MENU, ...PICK_SETTLE];
const WAITING_EXPORTER = `thread "${EXPORTER.title}, Fake agent, harness-demo, Waiting for you"`;
const SETTLE = process.platform === "darwin" ? "key cmd-shift-s" : "key ctrl-shift-s";
const SHOW_THREADS = process.platform === "darwin" ? "key cmd-b" : "key ctrl-b";
const buttonOf = (label: string) => `press pressable "${label}"`;
const VIEW = [buttonOf("Settled, 3 threads")];
const VIEW_AND_HOVER = [...VIEW, `hover ${settledRow(EXPORTER)}`];

function both(shown: Shown): Shown[] {
  return [shown, { ...shown, name: `${shown.name}-dark`, isDark: true }];
}

const SHOWN: Shown[] = [
  ...both({ name: "settled-button", kept: LOOSE, steps: [`hover ${inRelease(NOTES)}`] }),
  { name: "settled-hover-first", kept: LOOSE, steps: [`hover ${inRelease(PLAN)}`] },
  { name: "settled-none", kept: NONE },
  { name: "settled-menu", kept: NONE, steps: MENU },
  ...both({ name: "settled-ask", kept: NONE, steps: ASK }),
  {
    name: "settled-ask-small",
    kept: EXPORTER_OPEN,
    steps: [SHOW_THREADS, "key shift-f10", ...PICK_SETTLE],
    size: SMALLEST,
  },
  ...both({
    name: "settled-working-row",
    kept: EXPORTER_OPEN,
    message: "permissions",
    steps: [`hover ${WAITING_EXPORTER}`],
  }),
  {
    name: "settled-working-menu",
    kept: EXPORTER_OPEN,
    message: "permissions",
    steps: [`press ${WAITING_EXPORTER}`, "key shift-f10"],
  },
  {
    name: "settled-ask-working",
    kept: EXPORTER_OPEN,
    message: "permissions",
    steps: [`press ${inRelease(PLAN)}`, SETTLE],
  },
  { name: "settled-only-this", kept: NONE, steps: [...ASK, 'press button "Settle only this one"'] },
  { name: "settled-all", kept: NONE, steps: [...ASK, 'press primary button "Settle all 3"'] },
  { name: "settled-top", kept: settling([PLAN.id], { open: LOGIN.id }) },
  ...both({ name: "settled-view", kept: VIEWED, steps: VIEW_AND_HOVER }),
  { name: "settled-view-menu", kept: VIEWED, steps: [...VIEW, "key shift-f10"] },
  {
    name: "settled-search",
    kept: VIEWED,
    steps: [...VIEW, 'press text field "Search threads" = ""', "type login"],
  },
  ...both({ name: "settled-empty", kept: NONE, steps: [buttonOf("Settled, no threads")] }),
  { name: "settled-everything", kept: EVERYTHING },
  ...both({
    name: "settled-reader",
    kept: VIEWED,
    steps: [...VIEW, `press ${settledRow(LOGIN)}`],
  }),
  { name: "settled-by-agent-row", kept: FOR_AGENT, message: "settle-other" },
  {
    name: "settled-refused",
    kept: NONE,
    message: "settle-blind",
    steps: [buttonOf(`Settle thread ${EXPORTER.id}`)],
    size: WHOLE_ANSWER,
  },
  {
    name: "settled-narrow",
    kept: { ...LOOSE, sidebarWidth: SMALLEST_SIDEBAR },
    steps: [`hover ${inRelease(NOTES)}`],
  },
  {
    name: "settled-view-narrow",
    kept: { ...VIEWED, sidebarWidth: SMALLEST_SIDEBAR },
    steps: VIEW_AND_HOVER,
  },
];

export const settledScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
