import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../tools/snapshot";

type Appearance = "light" | "dark";

type Shown = {
  name: string;
  message?: string;
  size?: string;
  steps?: string[];
  appearance?: Appearance;
};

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

const SHOWN: Shown[] = [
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

function scene(shown: Shown): Scene {
  return {
    name: shown.name,
    args: ["--fake", "--folder", "/tmp/harness-demo"],
    env: (scratch) => ({
      A_APPEARANCE: shown.appearance ?? "light",
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      UI_KIT_SNAPSHOT_SIZE: shown.size ?? AS_IT_OPENS,
      UI_KIT_SNAPSHOT_STEPS: (shown.steps ?? []).join(STEP_SEPARATOR),
      ...(shown.message ? { HARNESS_DEV_PROMPT: shown.message } : {}),
    }),
    prepare: () => {
      mkdirSync("/tmp/harness-demo", { recursive: true });
    },
  };
}

const CAN_TAKE_STEPS = process.platform !== "win32";

export const consoleScenes: Scene[] = CAN_TAKE_STEPS ? SHOWN.map(scene) : [];
