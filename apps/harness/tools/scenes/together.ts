import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";
import { type Age, usedBefore } from "./age";
import { type SeedGroup, type Sender, type Talk, writeSeed } from "./seed";

type Thread = {
  id: number;
  used: Age;
  title: string;
  has_given_title?: boolean;
  group?: number;
  parent?: number;
  creator?: Sender;
  picks?: Record<string, Record<string, string>>;
  halted?: boolean;
  folded?: boolean;
  aside?: boolean;
  notes_seen?: [group: number, revision: number];
  unsent?: { text?: string; queue?: { text: string; from?: Sender }[] };
  folder?: string;
  isUnheard?: boolean;
  started?: boolean;
};

export type Kept = {
  groups?: SeedGroup[];
  threads: Thread[];
  open?: number | null;
  sidebarWidth?: number;
  defaultModes?: Record<string, string>;
};

export type Shown = {
  name: string;
  kept: Kept;
  message?: string;
  steps?: string[];
  size?: string;
  isDark?: boolean;
  hasSecond?: boolean;
};

const HOME = "/tmp/harness-demo";
const STEP_SEPARATOR = "\u001f";
const CAN_TAKE_STEPS = process.platform !== "win32";

const RELEASE: SeedGroup = { id: 8, name: "Release" };
const PLAN: Thread = { id: 1, used: { minutes: 3 }, title: "Plan the release" };
const LOGIN: Thread = { id: 2, used: { hours: 4 }, title: "Fix the login page" };
const ONE: Kept = { threads: [PLAN, LOGIN] };

const PLANNING: Kept = {
  threads: [{ ...PLAN, picks: { fake: { mode: "plan" } } }, LOGIN],
};

const BELOW = ["Exporter", "Columns", "Widths", "Rounding", "Edge cases"];

const TREE: Thread[] = BELOW.map((title, at) => {
  const parent = at === 0 ? PLAN.id : at + 2;
  const above = at === 0 ? PLAN.title : BELOW[at - 1];

  return {
    id: at + 3,
    used: { hours: at + 1 },
    title,
    parent,
    creator: { thread: parent, title: above ?? PLAN.title },
  };
});

const SIX_LEVELS: Kept = {
  groups: [RELEASE],
  threads: [{ ...PLAN, group: RELEASE.id }, ...TREE, LOGIN],
};

const PLANNER: Sender = { thread: PLAN.id, title: PLAN.title };

const EXPORTER: Thread = {
  id: 3,
  used: { minutes: 2 },
  title: "Exporter",
  parent: PLAN.id,
  creator: PLANNER,
};

const PROMPT_WAITING: Thread = {
  ...EXPORTER,
  unsent: { queue: [{ text: "Fix the exporter", from: PLANNER }] },
  isUnheard: true,
};

const OWN_WAITING: Thread = {
  ...LOGIN,
  unsent: { queue: [{ text: "Then run the tests again" }] },
};

const AFTER_RESTART: Kept = { threads: [PLAN, PROMPT_WAITING, OWN_WAITING] };
const WITH_CREATOR: Kept = { threads: [PLAN, EXPORTER, LOGIN], open: EXPORTER.id };
const { parent: _, ...ORPHAN } = EXPORTER;
const CREATOR_GONE: Kept = { threads: [ORPHAN, LOGIN], open: EXPORTER.id };

const OPEN_FAILED = 'press thread "Exporter, Fake agent, Failed"';
const OPEN_WAITING = 'press thread "Exporter, Fake agent, Waiting for you"';
const LEAVE_ROW = 'hover text field "Message" = ""';
const OPEN_REFUSED = 'press pressable "Start a thread"';
const OPEN_STARTED = ['press pressable "Started “Exporter”"'];
const OPEN_OPTIONS = 'press select "Fake Large"';

export const WHOLE_REPLY = "1300x1700";

const SHOWN: Shown[] = [
  { name: "together-start", kept: ONE, message: "start-thread" },
  { name: "together-start-dark", kept: ONE, message: "start-thread", isDark: true },
  { name: "together-several", kept: ONE, message: "start-threads" },
  {
    name: "together-opened",
    kept: ONE,
    message: "start-thread",
    steps: OPEN_STARTED,
    size: WHOLE_REPLY,
  },
  { name: "together-tree", kept: SIX_LEVELS },
  {
    name: "together-plan",
    kept: PLANNING,
    message: "start-thread",
    steps: [...OPEN_STARTED, OPEN_OPTIONS],
  },
  {
    name: "together-failed",
    kept: ONE,
    message: "start-signed-out",
    steps: [OPEN_FAILED, LEAVE_ROW],
  },
  { name: "together-waiting", kept: AFTER_RESTART, steps: [OPEN_WAITING, LEAVE_ROW] },
  {
    name: "together-waiting-dark",
    kept: AFTER_RESTART,
    steps: [OPEN_WAITING, LEAVE_ROW],
    isDark: true,
  },
  { name: "together-waiting-unopened", kept: AFTER_RESTART },
  { name: "together-details", kept: WITH_CREATOR },
  { name: "together-details-gone", kept: CREATOR_GONE },
  { name: "together-wrong", kept: ONE, message: "start-wrong", steps: [OPEN_REFUSED] },
];

type Below = { id: number; title: string; hours: number };

export function below(parent: Thread, { id, title, hours }: Below): Thread {
  return {
    id,
    used: { hours },
    title,
    parent: parent.id,
    creator: { thread: parent.id, title: parent.title },
  };
}

function sessionOf(thread: Thread): { session: string; talk: Talk; settled: boolean } {
  return { session: `fake-together-${thread.id}`, talk: talkOf(thread), settled: true };
}

function talkOf({ title, creator }: Thread): Talk {
  return [
    { said: title, ...(creator ? { from: creator } : {}) },
    { event: "text", data: { messageId: "a1", text: "It is done." } },
  ];
}

export function writeData(data: string, kept: Kept): void {
  const { groups = [], threads, open = PLAN.id } = kept;
  const { sidebarWidth, defaultModes = {} } = kept;

  mkdirSync(data, { recursive: true });

  writeSeed(data, {
    ...(sidebarWidth === undefined ? {} : { sidebarWidth }),
    defaultModes,
    groups,
    threads: threads.map(({ isUnheard, started = true, folder = HOME, ...thread }) => ({
      ...thread,
      folder,
      used: usedBefore(thread.used),
      ...(isUnheard || !started ? {} : sessionOf(thread)),
      started,
    })),
    open: open ?? undefined,
  });
}

export function scene(shown: Shown): Scene {
  return {
    name: shown.name,
    args: ["--fake", "--no-console"],
    env: (scratch) => ({
      A_APPEARANCE: shown.isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(shown.hasSecond ? { HARNESS_FAKE_SECOND: "ready" } : {}),
      ...(shown.size ? { UI_KIT_SNAPSHOT_SIZE: shown.size } : {}),
      ...(shown.steps ? { UI_KIT_SNAPSHOT_STEPS: shown.steps.join(STEP_SEPARATOR) } : {}),
      ...(shown.message ? { HARNESS_DEV_PROMPT: shown.message } : {}),
    }),
    prepare: (scratch) => {
      for (const { folder = HOME } of shown.kept.threads) {
        mkdirSync(folder, { recursive: true });
      }

      writeData(join(scratch, "data"), shown.kept);
    },
  };
}

export const togetherScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
