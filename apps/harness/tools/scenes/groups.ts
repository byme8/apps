import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";
import { type Age, usedBefore } from "./age";
import { type Talk, writeSeed } from "./seed";

type Group = { id: number; name: string; collapsed?: boolean };

type Thread = {
  id: number;
  folder: string;
  used: Age;
  title: string;
  group?: number;
  parent?: number;
};

type Kept = { groups: Group[]; threads: Thread[]; open: number; sidebarWidth?: number };

type Shown = {
  name: string;
  kept: Kept;
  message?: string;
  steps?: string[];
};

const HOME = "/tmp/harness-demo";
const SHOP = "/tmp/harness-shop";
const SMALLEST_SIDEBAR = 208;
const STEP_SEPARATOR = "\u001f";
const CAN_TAKE_STEPS = process.platform !== "win32";

const RELEASE: Group = { id: 8, name: "Release" };
const LATER: Group = { id: 9, name: "Later" };
const INVOICES: Group = { id: 7, name: "Invoices" };

const LOGIN: Thread = { id: 1, folder: HOME, used: { minutes: 3 }, title: "Fix the login page" };
const PRICES: Thread = { id: 2, folder: SHOP, used: { minutes: 12 }, title: "Round the prices" };

const ROWS: Thread = {
  id: 3,
  folder: HOME,
  used: { hours: 4 },
  title: "Measure the rows again",
};

const TOTALS: Thread = { id: 4, folder: SHOP, used: { hours: 21 }, title: "Compare the totals" };
const ICONS: Thread = { id: 5, folder: HOME, used: { days: 2 }, title: "Replace the icons" };

const IN_RELEASE: Thread[] = [
  { ...LOGIN, group: RELEASE.id },
  { ...PRICES, parent: LOGIN.id },
];

const SEVERAL: Kept = {
  groups: [RELEASE, LATER],
  threads: [...IN_RELEASE, ROWS, TOTALS, { ...ICONS, group: LATER.id }],
  open: LOGIN.id,
};

const COLLAPSED: Kept = {
  ...SEVERAL,
  groups: [{ ...RELEASE, collapsed: true }, LATER],
};

const WITH_EMPTY: Kept = {
  groups: [RELEASE, LATER],
  threads: [...IN_RELEASE, ROWS, TOTALS],
  open: LOGIN.id,
};

const OF_OTHER_FOLDER: Kept = {
  ...WITH_EMPTY,
  groups: [RELEASE, LATER, INVOICES],
  threads: [...IN_RELEASE, ROWS, { ...TOTALS, group: INVOICES.id }],
};

const NARROW: Kept = { ...SEVERAL, sidebarWidth: SMALLEST_SIDEBAR };

const SELECT_ROW = `press thread "${LOGIN.title}, Fake agent, harness-demo"`;
const OPEN_MENU = [SELECT_ROW, "key shift-f10"];
const OPEN_MOVE_TO = [...OPEN_MENU, "key down", "key down", "key down", "key right"];
const OPEN_GROUP_MENU = [SELECT_ROW, "key home", "key shift-f10"];
const ASK_FOR_GROUP = [...OPEN_MOVE_TO, "key end", "key up", "key enter"];

const NEW_GROUP = 'icon button "U+E2F8"';
const ADD_GROUP = [`press ${NEW_GROUP}`, "type Checkout", "key enter"];
const ONLY_DEMO = ['press icon button "U+E268"', "type demo", "key enter", "key escape"];
const RELEASE_HEADER = 'section "Release, 2"';
const LATER_HEADER = 'section "Later, 1"';
const EMPTY_HEADER = 'section "Later, 0"';
const plusOf = (group: Group) => `new thread "New thread in ${group.name}"`;

const SHOWN: Shown[] = [
  { name: "groups-several", kept: SEVERAL },
  { name: "groups-waiting", kept: COLLAPSED, message: "permissions" },
  { name: "groups-empty", kept: WITH_EMPTY },
  { name: "groups-row-menu", kept: SEVERAL, steps: OPEN_MOVE_TO },
  { name: "groups-header-menu", kept: SEVERAL, steps: OPEN_GROUP_MENU },
  { name: "groups-header-focus", kept: SEVERAL, steps: [SELECT_ROW, "key home"] },
  { name: "groups-name-empty", kept: SEVERAL, steps: [...ASK_FOR_GROUP, "key enter"] },
  {
    name: "groups-name-taken",
    kept: SEVERAL,
    steps: [...ASK_FOR_GROUP, `type ${RELEASE.name}`, "key enter"],
  },
  { name: "groups-rename", kept: SEVERAL, steps: [...OPEN_GROUP_MENU, "key down", "key enter"] },
  {
    name: "groups-created",
    kept: SEVERAL,
    steps: [...ASK_FOR_GROUP, "type Next week", "key enter"],
  },
  {
    name: "groups-deleted",
    kept: SEVERAL,
    steps: [...OPEN_GROUP_MENU, "key end", "key enter"],
  },
  { name: "groups-tools", kept: SEVERAL, steps: [`hover ${NEW_GROUP}`] },
  {
    name: "groups-tools-narrow",
    kept: NARROW,
    steps: ['press text field "Search threads" = ""', "type login"],
  },
  { name: "groups-new", kept: SEVERAL, steps: ADD_GROUP },
  {
    name: "groups-new-taken",
    kept: SEVERAL,
    steps: [`press ${NEW_GROUP}`, `type ${RELEASE.name}`, "key enter"],
  },
  { name: "groups-new-filtered", kept: OF_OTHER_FOLDER, steps: [...ONLY_DEMO, ...ADD_GROUP] },
  {
    name: "groups-plus",
    kept: SEVERAL,
    steps: [`hover ${RELEASE_HEADER}`, `hover ${plusOf(RELEASE)}`],
  },
  {
    name: "groups-draft",
    kept: SEVERAL,
    steps: [`hover ${RELEASE_HEADER}`, `press ${plusOf(RELEASE)}`],
  },
  {
    name: "groups-draft-empty",
    kept: WITH_EMPTY,
    steps: [`hover ${EMPTY_HEADER}`, `press ${plusOf(LATER)}`],
  },
  {
    name: "groups-drag-up",
    kept: SEVERAL,
    steps: [`drag ${LATER_HEADER} -> ${RELEASE_HEADER}`],
  },
  {
    name: "groups-drag-down",
    kept: SEVERAL,
    steps: [`drag ${RELEASE_HEADER} -> ${LATER_HEADER}`],
  },
  {
    name: "groups-dropped",
    kept: SEVERAL,
    steps: [`drop ${LATER_HEADER} -> ${RELEASE_HEADER}`],
  },
];

function sessionOf(thread: Thread): string {
  return `fake-group-${thread.id}`;
}

function talkOf(thread: Thread): Talk {
  return [
    { said: thread.title },
    { event: "text", data: { messageId: "a1", text: "It is done." } },
  ];
}

function writeData(data: string, { groups, threads, open, sidebarWidth }: Kept): void {
  mkdirSync(data, { recursive: true });

  writeSeed(data, {
    ...(sidebarWidth === undefined ? {} : { sidebarWidth }),
    groups,
    threads: threads.map((thread) => ({
      ...thread,
      used: usedBefore(thread.used),
      session: sessionOf(thread),
      talk: talkOf(thread),
      started: true,
      settled: true,
    })),
    open,
  });
}

function scene(shown: Shown, appearance: "light" | "dark"): Scene {
  return {
    name: appearance === "dark" ? `${shown.name}-dark` : shown.name,
    args: ["--fake", "--no-console"],
    env: (scratch) => ({
      A_APPEARANCE: appearance,
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(shown.steps ? { UI_KIT_SNAPSHOT_STEPS: shown.steps.join(STEP_SEPARATOR) } : {}),
      ...(shown.message ? { HARNESS_DEV_PROMPT: shown.message } : {}),
    }),
    prepare: (scratch) => {
      mkdirSync(HOME, { recursive: true });
      mkdirSync(SHOP, { recursive: true });
      writeData(join(scratch, "data"), shown.kept);
    },
  };
}

export const groupScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).flatMap(
  (shown) => [scene(shown, "light"), scene(shown, "dark")],
);
