import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";
import { writeSeed } from "./seed";

type Shown = {
  name: string;
  size?: string;
  isDark?: boolean;
  steps?: string[];
  defaultMode?: string;
  hasSecond?: boolean;
};

const FOLDER = "/tmp/harness-demo";
const AS_IT_OPENS = "760x560";
const SMALLEST = "480x360";
const STEP_SEPARATOR = "\u001f";
const CAN_TAKE_STEPS = process.platform !== "win32";

const OPEN_MENU = ['press select "Set by Fake agent"'];
const PICK_LAST = [...OPEN_MENU, "key up", "key enter"];

const SHOWN: Shown[] = [
  { name: "settings" },
  { name: "settings-dark", isDark: true },
  { name: "settings-smallest", size: SMALLEST },
  { name: "settings-mode-menu", steps: OPEN_MENU },
  { name: "settings-mode-menu-dark", steps: OPEN_MENU, isDark: true },
  { name: "settings-mode-menu-smallest", steps: OPEN_MENU, size: SMALLEST },
  { name: "settings-mode-bypass", steps: PICK_LAST },
  { name: "settings-mode-bypass-dark", steps: PICK_LAST, isDark: true },
  { name: "settings-mode-auto", defaultMode: "auto" },
  { name: "settings-two", hasSecond: true },
];

function scene(shown: Shown): Scene {
  const { name, size = AS_IT_OPENS, isDark, steps, defaultMode, hasSecond } = shown;

  return {
    name,
    args: ["--fake", "--no-console", "--folder", FOLDER],
    env: (scratch) => ({
      A_APPEARANCE: isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      UI_KIT_SNAPSHOT_SIZE: size,
      ...(hasSecond ? { HARNESS_FAKE_SECOND: "ready" } : {}),
      ...(steps ? { UI_KIT_SNAPSHOT_STEPS: steps.join(STEP_SEPARATOR) } : {}),
    }),
    prepare: (scratch) => {
      mkdirSync(FOLDER, { recursive: true });

      if (defaultMode) {
        const data = join(scratch, "data");

        mkdirSync(data, { recursive: true });
        writeSeed(data, { defaultModes: { fake: defaultMode } });
      }
    },
  };
}

export const settingsScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
