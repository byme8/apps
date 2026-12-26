import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";
import { long } from "../../server/src/providers/fake/scenarios/replies/long";
import { type Age, usedBefore } from "./age";
import { type Talk, writeSeed } from "./seed";

type SavedThread = {
  id: number;
  folder: string;
  used: Age;
  harness?: string;
  title?: string;
  session?: string;
  isForgotten?: boolean;
  started?: boolean;
  settled?: boolean;
  unseen?: boolean;
  aside?: boolean;
  unsent?: { text: string };
  talk?: Talk;
};

type Kept = { threads: SavedThread[]; open?: number; sidebarWidth?: number };

type Shown = {
  name: string;
  kept?: Kept;
  database?: string;
  message?: string;
  size?: string;
  steps?: string[];
  isDark?: boolean;
};

const DATA = "data";
const HOME = "/tmp/harness-demo";
const SHOP = "/tmp/harness-shop";
const MISSING = "/tmp/harness-demo-missing";
const SMALLEST = "480x360";
const SMALLEST_SIDEBAR = 208;
const STEP_SEPARATOR = "\u001f";
const COMMAND = process.platform === "darwin" ? "cmd" : "ctrl";
const LOGIN_SESSION = "fake-login";
const NEXT = "Now the other page";

const LOGIN: SavedThread = {
  id: 1,
  folder: HOME,
  used: { minutes: 3 },
  title: "Fix the login page",
  session: LOGIN_SESSION,
  started: true,
  settled: true,
};

const ROWS: SavedThread = {
  id: 2,
  folder: HOME,
  used: { minutes: 12 },
  title: "Measure the rows of the list again when the window becomes narrower",
  session: "fake-rows",
  started: true,
  settled: true,
  unseen: true,
};

const PRICES: SavedThread = {
  id: 3,
  folder: SHOP,
  used: { hours: 21 },
  title: "Round the prices",
  session: "fake-prices",
  started: true,
  settled: true,
};

const DRAFT: SavedThread = {
  id: 4,
  folder: SHOP,
  used: { days: 2 },
  unsent: { text: "Why does the total differ from the sum of the rows?" },
};

const SEVERAL: Kept = { threads: [LOGIN, ROWS, PRICES, DRAFT], open: 1 };
const WITH_DRAFT: Kept = { ...SEVERAL, open: 4 };
const WITH_LONG_TITLE: Kept = { ...SEVERAL, open: 2, sidebarWidth: SMALLEST_SIDEBAR };
const WITH_SETTLED: Kept = { threads: [LOGIN, ROWS, { ...PRICES, aside: true }], open: 1 };

const FOLDER_GONE: Kept = {
  threads: [{ ...LOGIN, folder: MISSING, unsent: { text: NEXT } }, PRICES],
  open: 1,
};

const SESSION_GONE: Kept = {
  threads: [{ ...LOGIN, session: "fake-gone", isForgotten: true }, PRICES],
  open: 1,
};

const UNKNOWN_AGENT: Kept = { threads: [{ ...LOGIN, harness: "other" }, PRICES], open: 1 };
const NOTHING_OPEN: Kept = { threads: [LOGIN, ROWS, PRICES] };

const LOGIN_TALK: Talk = [
  { said: "Fix the login page" },
  {
    event: "text",
    data: { messageId: "a1", text: "The form lost its **submit** handler. It is back." },
  },
];

const LONG_TALK: Talk = long.steps.flatMap((step, at) =>
  step.do === "say" ? [{ event: "text", data: { messageId: `a${at}`, text: step.text } }] : [],
);

const LONG: Kept = {
  threads: [{ ...LOGIN, title: "Long", talk: [{ said: "long" }, ...LONG_TALK] }],
  open: 1,
};

function typing(before: string, more: string): string[] {
  return [`press text field "Message" = "${before}"`, "key end", `type ${more}`];
}

const SEARCH = ['press text field "Search threads" = ""', "type login"];
const FILTER = ['press icon button "U+E268"'];
const FILTER_KEYS = [...FILTER, "key down", "key shift-enter", "key down", "key shift-enter"];
const NEW = ['press icon button "U+E34C"'];
const DRAFT_FOLDER = [`key ${COMMAND}-n`, 'press pressable "Folder: harness-demo"'];
const DRAFT_ROW = `thread "${DRAFT.unsent?.text}, Fake agent, Draft"`;
const DRAFT_MENU = [`press ${DRAFT_ROW}`, "key shift-f10"];
const OVER = [`key ${COMMAND}-b`];
const OVER_SETTLED = [...OVER, 'press pressable "Settled, 1 thread"'];
const PRESS_THREADS = ['press icon button "U+E2F0"'];

function both(shown: Shown): Shown[] {
  return [shown, { ...shown, name: `${shown.name}-dark`, isDark: true }];
}

const SHOWN: Shown[] = [
  { name: "long", kept: LONG },
  { name: "threads-empty" },
  { name: "threads-nothing-open", kept: NOTHING_OPEN },
  ...both({ name: "threads-several", kept: SEVERAL }),
  { name: "threads-search", kept: SEVERAL, steps: SEARCH },
  { name: "threads-filter", kept: SEVERAL, steps: FILTER },
  { name: "threads-filter-dark", kept: SEVERAL, steps: FILTER, isDark: true },
  { name: "threads-filtered", kept: SEVERAL, steps: [...FILTER, "key down", "key enter"] },
  { name: "threads-filter-keys", kept: SEVERAL, steps: FILTER_KEYS },
  { name: "threads-working", kept: SEVERAL, message: "permissions" },
  { name: "threads-draft", kept: WITH_DRAFT },
  { name: "threads-narrow", kept: SEVERAL, size: "600x700" },
  ...both({ name: "threads-smallest", kept: SEVERAL, size: SMALLEST }),
  ...both({ name: "threads-title-long", kept: WITH_LONG_TITLE, size: "640x480" }),
  ...both({ name: "threads-over", kept: SEVERAL, size: "600x700", steps: OVER }),
  ...both({ name: "threads-over-smallest", kept: SEVERAL, size: SMALLEST, steps: PRESS_THREADS }),
  { name: "threads-over-settled", kept: WITH_SETTLED, size: SMALLEST, steps: OVER_SETTLED },
  ...both({ name: "threads-draft-hover", kept: SEVERAL, steps: [`hover ${DRAFT_ROW}`] }),
  { name: "threads-draft-menu", kept: SEVERAL, steps: DRAFT_MENU },
  ...both({ name: "threads-new", kept: SEVERAL, steps: NEW }),
  { name: "threads-new-draft", kept: SEVERAL, steps: [`key ${COMMAND}-n`] },
  { name: "threads-draft-folder", kept: SEVERAL, steps: DRAFT_FOLDER },
  { name: "threads-draft-smallest", kept: SEVERAL, size: SMALLEST, steps: [`key ${COMMAND}-n`] },
  {
    name: "threads-discard-draft",
    kept: WITH_DRAFT,
    steps: [`press ${DRAFT_ROW}`, "key delete"],
  },
  { name: "threads-folder-gone", kept: FOLDER_GONE, steps: typing(NEXT, "s") },
  {
    name: "threads-remove",
    kept: FOLDER_GONE,
    steps: [...typing(NEXT, "s"), 'press button "Remove"'],
  },
  {
    name: "threads-session-gone",
    kept: SESSION_GONE,
    steps: [...typing("", NEXT), "key enter"],
  },
  { name: "threads-unknown-agent", kept: UNKNOWN_AGENT },
  { name: "threads-broken-file", database: "this is not a database" },
];

function writeData(data: string, { kept, database }: Shown): void {
  mkdirSync(data, { recursive: true });

  if (database !== undefined) {
    writeFileSync(join(data, "harness.db"), database);
  }

  if (kept) {
    const threads = kept.threads.map((thread) => ({
      ...thread,
      used: usedBefore(thread.used),
      talk: thread.talk ?? (thread.session ? LOGIN_TALK : []),
    }));

    writeSeed(data, { ...kept, threads });
  }
}

function scene(shown: Shown): Scene {
  return {
    name: shown.name,
    args: ["--fake", "--no-console"],
    env: (scratch) => ({
      A_APPEARANCE: shown.isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, DATA),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(shown.size ? { UI_KIT_SNAPSHOT_SIZE: shown.size } : {}),
      ...(shown.steps ? { UI_KIT_SNAPSHOT_STEPS: shown.steps.join(STEP_SEPARATOR) } : {}),
      ...(shown.message ? { HARNESS_DEV_PROMPT: shown.message } : {}),
    }),
    prepare: (scratch) => {
      mkdirSync(HOME, { recursive: true });
      mkdirSync(SHOP, { recursive: true });
      writeData(join(scratch, DATA), shown);
    },
  };
}

const CAN_TAKE_STEPS = process.platform !== "win32";

export const threadScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
