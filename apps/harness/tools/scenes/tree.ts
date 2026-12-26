import type { Scene } from "../../../../tools/snapshot";
import { type Kept, type Shown, below, scene } from "./together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const SHOP = "/tmp/harness-shop";
const SMALLEST_SIDEBAR = 208;
const SMALL_WINDOW = "640x480";

const RELEASE = { id: 8, name: "Release" };
const CHECKOUT = { id: 9, name: "Checkout" };

const PLAN: Thread = {
  id: 1,
  used: { minutes: 3 },
  title: "Plan the release",
  group: RELEASE.id,
};

const EXPORTER = below(PLAN, { id: 2, title: "Exporter", hours: 1 });

const COLUMNS: Thread = {
  ...below(EXPORTER, { id: 3, title: "Columns", hours: 2 }),
  unsent: { queue: [{ text: "Round the widths", from: { thread: PLAN.id, title: PLAN.title } }] },
};

const WIDTHS = below(EXPORTER, { id: 4, title: "Widths", hours: 3 });
const NOTES = below(PLAN, { id: 5, title: "Release notes", hours: 4 });

const PRICES: Thread = {
  ...below(NOTES, { id: 6, title: "Round the prices", hours: 5 }),
  folder: SHOP,
};

const LOGIN: Thread = {
  id: 7,
  used: { hours: 6 },
  title: "Fix the login page",
  group: CHECKOUT.id,
};

const ICONS: Thread = { id: 10, used: { days: 2 }, title: "Replace the icons" };

const TREE: Kept = {
  groups: [RELEASE, CHECKOUT],
  threads: [PLAN, EXPORTER, COLUMNS, WIDTHS, NOTES, PRICES, LOGIN, ICONS],
};

const QUESTION: Thread = {
  id: 9,
  used: { minutes: 1 },
  title: "",
  group: RELEASE.id,
  unsent: { text: "Which tables go into the release?" },
  started: false,
};

const WITH_QUESTION: Kept = { ...TREE, threads: [...TREE.threads, QUESTION] };

const NARROW: Kept = { ...TREE, sidebarWidth: SMALLEST_SIDEBAR };

const EXPORTER_ROW = 'thread "Exporter, Fake agent, harness-demo"';
const WIDTHS_ROW = 'thread "Widths, Fake agent, harness-demo"';
const PRICES_ROW = 'thread "Round the prices, Fake agent, harness-shop"';
const LOGIN_ROW = 'thread "Fix the login page, Fake agent, harness-demo"';
const CHECKOUT_HEADER = 'section "Checkout, 1"';
const FOLDER_HEADER = 'section "harness-demo, 1"';

const DRAG = [`drag ${EXPORTER_ROW} -> ${CHECKOUT_HEADER}`];
const DROP = [`drop ${EXPORTER_ROW} -> ${CHECKOUT_HEADER}`];
const OPEN_MENU = [`press ${EXPORTER_ROW}`, "key shift-f10"];
const OPEN_MOVE_TO = [...OPEN_MENU, "key down", "key down", "key down", "key right"];
const MOVE_UNDER = [...OPEN_MENU, "key down", "key down", "key down", "key down", "key enter"];
const START_UNDER = [...OPEN_MENU, "key down", "key enter"];
const REMOVE = [`press ${EXPORTER_ROW}`, "key delete"];
const FILTER = ['press icon button "U+E268"', "type shop", "key enter", "key escape"];

const SHOWN: Shown[] = [
  { name: "tree-drag", kept: TREE, steps: DRAG },
  { name: "tree-drag-dark", kept: TREE, steps: DRAG, isDark: true },
  { name: "tree-drag-under", kept: TREE, steps: [`drag ${EXPORTER_ROW} -> ${LOGIN_ROW}`] },
  { name: "tree-drag-refused", kept: TREE, steps: [`drag ${EXPORTER_ROW} -> ${WIDTHS_ROW}`] },
  { name: "tree-drag-folder", kept: TREE, steps: [`drag ${PRICES_ROW} -> ${FOLDER_HEADER}`] },
  { name: "tree-dropped", kept: TREE, steps: DROP },
  { name: "tree-dropped-dark", kept: TREE, steps: DROP, isDark: true },
  { name: "tree-menu", kept: TREE, steps: OPEN_MENU },
  { name: "tree-menu-dark", kept: TREE, steps: OPEN_MENU, isDark: true },
  { name: "tree-move-to", kept: TREE, steps: OPEN_MOVE_TO },
  { name: "tree-move-under", kept: TREE, steps: MOVE_UNDER },
  { name: "tree-move-under-dark", kept: TREE, steps: MOVE_UNDER, isDark: true },
  { name: "tree-draft", kept: TREE, steps: START_UNDER },
  { name: "tree-draft-dark", kept: TREE, steps: START_UNDER, isDark: true },
  { name: "tree-draft-group", kept: WITH_QUESTION },
  { name: "tree-remove", kept: TREE, steps: REMOVE },
  { name: "tree-remove-dark", kept: TREE, steps: REMOVE, isDark: true },
  {
    name: "tree-removed-one",
    kept: TREE,
    steps: [...REMOVE, 'press button "Remove only this one"'],
  },
  {
    name: "tree-removed-all",
    kept: TREE,
    steps: [...REMOVE, 'press primary button "Remove all 3"'],
  },
  { name: "tree-filter", kept: TREE, steps: FILTER },
  { name: "tree-narrow-drag", kept: NARROW, steps: DRAG },
  { name: "tree-narrow-drag-dark", kept: NARROW, steps: DRAG, isDark: true },
  { name: "tree-narrow-remove", kept: NARROW, steps: REMOVE, size: SMALL_WINDOW },
];

export const treeScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(scene);
