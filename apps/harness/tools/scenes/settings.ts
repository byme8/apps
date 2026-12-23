import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";

type Shown = {
  name: string;
  size: string;
  isDark?: boolean;
};

const FOLDER = "/tmp/harness-demo";
const AS_IT_OPENS = "760x560";
const SMALLEST = "480x360";

const SHOWN: Shown[] = [
  { name: "settings", size: AS_IT_OPENS },
  { name: "settings-dark", size: AS_IT_OPENS, isDark: true },
  { name: "settings-smallest", size: SMALLEST },
];

function scene({ name, size, isDark }: Shown): Scene {
  return {
    name,
    args: ["--fake", "--no-console", "--folder", FOLDER],
    env: (scratch) => ({
      A_APPEARANCE: isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      UI_KIT_SNAPSHOT_SIZE: size,
    }),
    prepare: () => {
      mkdirSync(FOLDER, { recursive: true });
    },
  };
}

export const settingsScenes: Scene[] = SHOWN.map(scene);
