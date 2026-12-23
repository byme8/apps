import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../tools/snapshot";
import { usedBefore } from "./scenes/age";
import { writeSeed } from "./scenes/seed";

type Appearance = "light" | "dark";

type SavedThread = {
  id: number;
  title: string;
  session?: string;
  isForgotten?: boolean;
  settled?: boolean;
};

type Shown = {
  name: string;
  message?: string;
  size?: string;
  steps?: string[];
  appearance?: Appearance;
  threads?: SavedThread[];
};

const FOLDER = "/tmp/harness-demo";
const DATA = "data";
const AS_IT_OPENS = "460x720";
const SMALLEST = "400x360";
const STEP_SEPARATOR = "\u001f";
const TABS_TO_PAUSE = 5;
const MESSAGE = "Why does the list jump?";

const REPLY_FIELD = 'press text field "Reply as the agent" = ""';
const ENDINGS = 'press icon button "U+E136"';

const REPLY = [REPLY_FIELD, "type The heights are kept **too long**.", "key enter"];

const START_SEARCH = [
  'press quiet button "Search"',
  'press segment "Later"',
  'press primary button "Start"',
];

const ASK_TO_EDIT = ['press quiet button "Edit"', 'press primary button "Ask for permission"'];

const TWO_QUESTIONS = ['press quiet button "Question"', 'press quiet button "Add a question"'];

const PLAY_WITH_PAUSE = [
  'press segment "Fast"',
  REPLY_FIELD,
  ...Array<string>(TABS_TO_PAUSE).fill("key tab"),
  "type 2",
  "key enter",
  'press pressable "Tools"',
  'press button "Play" #5',
];

const TWO_THREADS: SavedThread[] = [
  { id: 1, title: "Fix the login page" },
  { id: 2, title: "Measure the rows of the list again when the window becomes narrower" },
];

const GONE_THREAD: SavedThread[] = [
  {
    id: 1,
    title: "Fix the login page",
    session: "fake-gone",
    isForgotten: true,
    settled: true,
  },
];

const SHOWN: Shown[] = [
  { name: "console-no-thread", threads: [] },
  { name: "console-two-threads", threads: TWO_THREADS },
  { name: "console-gone", threads: GONE_THREAD, steps: REPLY },
  { name: "console-thread-scenarios", steps: ['press pressable "Threads"'] },
  { name: "console-start" },
  { name: "console-dark", appearance: "dark" },
  { name: "console-small", size: SMALLEST },
  { name: "console-message", message: MESSAGE },
  { name: "console-turn", message: MESSAGE, steps: [...REPLY, ...START_SEARCH] },
  {
    name: "console-turn-dark",
    message: MESSAGE,
    steps: [...REPLY, ...START_SEARCH],
    appearance: "dark",
  },
  { name: "console-edit", message: MESSAGE, steps: ['press quiet button "Edit"'] },
  { name: "console-question", message: MESSAGE, steps: TWO_QUESTIONS },
  { name: "console-plan", message: MESSAGE, steps: ['press quiet button "Plan"'] },
  { name: "console-asked", message: MESSAGE, steps: ASK_TO_EDIT },
  { name: "console-asked-small", message: MESSAGE, steps: ASK_TO_EDIT, size: SMALLEST },
  { name: "console-endings", message: MESSAGE, steps: [ENDINGS] },
  { name: "console-ended", message: MESSAGE, steps: [...REPLY, 'press button "End turn"'] },
  { name: "console-crashed", message: MESSAGE, steps: [ENDINGS, "key up", "key up", "key enter"] },
  { name: "console-playing", steps: PLAY_WITH_PAUSE },
  {
    name: "console-save",
    message: MESSAGE,
    steps: [...REPLY, 'press quiet button "Save as scenario"', "type my turn", "key enter"],
  },
];

function saveThreads(data: string, threads: SavedThread[]): void {
  mkdirSync(data, { recursive: true });

  writeSeed(data, {
    tabs: threads.map(({ id }) => ({ thread: id })),
    activeTab: threads.at(-1)?.id,
    threads: threads.map((thread) => ({
      ...thread,
      folder: FOLDER,
      used: usedBefore({ minutes: 3 }),
      started: true,
    })),
  });
}

function scene(shown: Shown): Scene {
  const { threads } = shown;

  return {
    name: shown.name,
    args: threads ? ["--fake"] : ["--fake", "--folder", FOLDER],
    env: (scratch) => ({
      A_APPEARANCE: shown.appearance ?? "light",
      HARNESS_DATA_DIR: join(scratch, DATA),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      UI_KIT_SNAPSHOT_SIZE: shown.size ?? AS_IT_OPENS,
      UI_KIT_SNAPSHOT_STEPS: (shown.steps ?? []).join(STEP_SEPARATOR),
      ...(shown.message ? { HARNESS_DEV_PROMPT: shown.message } : {}),
    }),
    prepare: (scratch) => {
      mkdirSync(FOLDER, { recursive: true });

      if (threads) {
        saveThreads(join(scratch, DATA), threads);
      }
    },
  };
}

const CAN_TAKE_STEPS = process.platform !== "win32";

export const consoleScenes: Scene[] = CAN_TAKE_STEPS ? SHOWN.map(scene) : [];
