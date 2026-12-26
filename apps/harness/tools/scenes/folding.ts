import type { Scene } from "../../../../tools/snapshot";
import { type Kept, type Shown, below, scene } from "./together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const SMALLEST_SIDEBAR = 208;

const PLAN: Thread = { id: 1, used: { minutes: 3 }, title: "Plan the release" };
const LOGIN: Thread = { id: 2, used: { hours: 4 }, title: "Fix the login page" };

const EXPORTER = below(PLAN, { id: 3, title: "Exporter", hours: 1 });
const COLUMNS = below(EXPORTER, { id: 4, title: "Columns", hours: 2 });
const WIDTHS = below(EXPORTER, { id: 5, title: "Widths", hours: 3 });
const NOTES = below(PLAN, { id: 6, title: "Release notes", hours: 4 });
const CHANGES = below(NOTES, { id: 7, title: "Collect the changes", hours: 5 });

const WAITING: Thread = {
  ...COLUMNS,
  unsent: { queue: [{ text: "Round the widths", from: { thread: PLAN.id, title: PLAN.title } }] },
};

const FOLDED: Kept = {
  threads: [PLAN, { ...EXPORTER, folded: true }, WAITING, WIDTHS, NOTES, CHANGES, LOGIN],
};

const LONG = [
  "Plan the release of the second version",
  "Exporter for the monthly tables",
  "Columns of the exported tables",
  "Widths of the narrow columns",
  "Rounding of the shown prices",
  "Edge cases of the rounding",
];

const DEEP = LONG.reduce<Thread[]>((threads, title, at) => {
  const parent = threads.at(-1);

  return [
    ...threads,
    parent ? below(parent, { id: at + 2, title, hours: at }) : { ...PLAN, title },
  ];
}, []);

const LAST_WAITS: Pick<Thread, "unsent"> = {
  unsent: { queue: [{ text: "Look at the last row" }] },
};

const NARROW: Kept = {
  sidebarWidth: SMALLEST_SIDEBAR,
  threads: DEEP.map((thread, at) => ({
    ...thread,
    ...(at === DEEP.length - 1 ? LAST_WAITS : {}),
  })),
};

const OPEN_EXPORTER = ['press fold "Unfold Exporter"', 'hover text field "Message" = ""'];

const SHOWN: Shown[] = [
  { name: "together-narrow", kept: NARROW },
  { name: "together-narrow-dark", kept: NARROW, isDark: true },
  { name: "together-folded", kept: FOLDED },
  { name: "together-folded-dark", kept: FOLDED, isDark: true },
  { name: "together-unfolded", kept: FOLDED, steps: OPEN_EXPORTER },
];

export const foldingScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
