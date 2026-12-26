import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";
import { writeSeed } from "./seed";

type Shown = {
  name: string;
  steps: string[];
  size?: string;
  isDark?: boolean;
  message?: string;
  hasSecond?: boolean;
  defaultMode?: string;
};

const FOLDER = "/tmp/harness-demo";
const SMALLEST = "480x360";
const STEP_SEPARATOR = "\u001f";

const START_AGENT = ['press text field "Message" = ""', "type a", "key backspace"];
const OPEN = 'press select "Default"';
const OPEN_STARTED = [...START_AGENT, 'press select "Fake Large"'];
const PICK_SMALL = 'press model "Fake Small"';
const OPEN_MODES = 'press select "Manual"';

const SHOWN: Shown[] = [
  { name: "options", steps: [OPEN] },
  { name: "options-search", steps: [OPEN, "type sm"] },
  { name: "options-no-match", steps: [OPEN, "type zzz"] },
  { name: "options-small", steps: [...OPEN_STARTED, PICK_SMALL] },
  { name: "options-modes", steps: [...OPEN_STARTED, OPEN_MODES] },
  { name: "options-default-mode", steps: [OPEN], defaultMode: "plan" },
  { name: "options-smallest", steps: [OPEN], size: SMALLEST },
  { name: "picker-two", steps: [OPEN], hasSecond: true },
  {
    name: "picker-two-busy",
    message: "permissions",
    steps: ['press select "Fake Large"'],
    hasSecond: true,
  },
];

function scene(shown: Shown): Scene {
  const { name, steps, size, isDark, message, hasSecond, defaultMode } = shown;

  return {
    name,
    args: ["--fake", "--no-console", "--folder", FOLDER],
    env: (scratch) => ({
      A_APPEARANCE: isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(hasSecond ? { HARNESS_FAKE_SECOND: "ready" } : {}),
      ...(message ? { HARNESS_DEV_PROMPT: message } : {}),
      ...(size ? { UI_KIT_SNAPSHOT_SIZE: size } : {}),
      UI_KIT_SNAPSHOT_STEPS: steps.join(STEP_SEPARATOR),
    }),
    prepare: (scratch) => {
      const data = join(scratch, "data");

      mkdirSync(FOLDER, { recursive: true });
      mkdirSync(data, { recursive: true });

      writeSeed(data, {
        offeredIn: [FOLDER],
        ...(defaultMode ? { defaultModes: { fake: defaultMode } } : {}),
      });
    },
  };
}

const IN_BOTH = SHOWN.flatMap((shown) => [
  shown,
  { ...shown, name: `${shown.name}-dark`, isDark: true },
]);

const CAN_TAKE_STEPS = process.platform !== "win32";

export const optionScenes: Scene[] = CAN_TAKE_STEPS ? IN_BOTH.map(scene) : [];
