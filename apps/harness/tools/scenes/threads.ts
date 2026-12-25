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
  unsent?: { text: string };
  talk?: Talk;
};

type Kept = {
  threads: SavedThread[];
  tabs: { thread: number; preview?: boolean; pinned?: boolean }[];
  activeTab?: number;
};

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

const SEVERAL: Kept = {
  threads: [LOGIN, ROWS, PRICES, DRAFT],
  tabs: [{ thread: 1, pinned: true }, { thread: 4 }, { thread: 3, preview: true }],
  activeTab: 1,
};

const WITH_DRAFT: Kept = { ...SEVERAL, activeTab: 4 };

const FOLDER_GONE: Kept = {
  threads: [{ ...LOGIN, folder: MISSING, unsent: { text: NEXT } }, PRICES],
  tabs: [{ thread: 1 }],
  activeTab: 1,
};

const SESSION_GONE: Kept = {
  threads: [{ ...LOGIN, session: "fake-gone", isForgotten: true }, PRICES],
  tabs: [{ thread: 1 }],
  activeTab: 1,
};

const UNKNOWN_AGENT: Kept = {
  threads: [{ ...LOGIN, harness: "other" }, PRICES],
  tabs: [{ thread: 1 }],
  activeTab: 1,
};

const NO_TABS: Kept = { threads: [LOGIN, ROWS, PRICES], tabs: [] };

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
  tabs: [{ thread: 1 }],
  activeTab: 1,
};

function typing(before: string, more: string): string[] {
  return [`press text field "Message" = "${before}"`, "key end", `type ${more}`];
}

const SEARCH = ['press text field "Search threads" = ""', "type login"];
const FILTER = ['press icon button "U+E268"'];
const NEW = ['press icon button "U+E34C"'];
const DRAFT_FOLDER = [`key ${COMMAND}-n`, 'press pressable "Folder: harness-demo"'];

const SHOWN: Shown[] = [
  { name: "long", kept: LONG },
  { name: "threads-empty" },
  { name: "threads-no-tabs", kept: NO_TABS },
  { name: "threads-several", kept: SEVERAL },
  { name: "threads-several-dark", kept: SEVERAL, isDark: true },
  { name: "threads-search", kept: SEVERAL, steps: SEARCH },
  { name: "threads-filter", kept: SEVERAL, steps: FILTER },
  { name: "threads-filter-dark", kept: SEVERAL, steps: FILTER, isDark: true },
  { name: "threads-filtered", kept: SEVERAL, steps: [...FILTER, "key down", "key enter"] },
  { name: "threads-working", kept: SEVERAL, message: "permissions" },
  { name: "threads-draft", kept: WITH_DRAFT },
  { name: "threads-narrow", kept: SEVERAL, size: "600x700" },
  { name: "threads-smallest", kept: SEVERAL, size: SMALLEST },
  { name: "threads-smallest-dark", kept: SEVERAL, size: SMALLEST, isDark: true },
  { name: "threads-new", kept: SEVERAL, steps: NEW },
  { name: "threads-new-dark", kept: SEVERAL, steps: NEW, isDark: true },
  { name: "threads-new-draft", kept: SEVERAL, steps: [`key ${COMMAND}-n`] },
  { name: "threads-draft-folder", kept: SEVERAL, steps: DRAFT_FOLDER },
  { name: "threads-draft-smallest", kept: SEVERAL, size: SMALLEST, steps: [`key ${COMMAND}-n`] },
  { name: "threads-close-draft", kept: WITH_DRAFT, steps: [`key ${COMMAND}-w`] },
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
