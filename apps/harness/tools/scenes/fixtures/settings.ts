import { SETTINGS_BATCHES } from "../../../web/test/fixtures/settings";
import type { Scene } from "../../snapshots";

const AS_IT_OPENS = { width: 760, height: 560 };
const WHOLE = { width: 760, height: 1040 };
const SMALLEST = { width: 480, height: 360 };

function scenesOf(suffix: string, look: Pick<Scene, "appearance" | "look">): Scene[] {
  return Object.entries(SETTINGS_BATCHES).map(([name, batch]) => ({
    name: `stub-settings-${name}${suffix}`,
    window: "settings",
    subject: "window",
    batch,
    ...look,
  }));
}

export const scenes: Scene[] = [
  ...scenesOf("", { appearance: "light", look: WHOLE }),
  ...scenesOf("-dark", { appearance: "dark", look: WHOLE }),
  ...scenesOf("-smallest", { appearance: "light", look: SMALLEST }),
  ...scenesOf("-opens", { appearance: "light", look: AS_IT_OPENS }),
];
