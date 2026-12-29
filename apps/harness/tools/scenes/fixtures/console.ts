import { CONSOLE_BATCHES } from "../../../web/test/fixtures/console";
import type { Scene } from "../../snapshots";

const USUAL = { width: 460, height: 720 };
const SMALLEST = { width: 400, height: 360 };
const DARK = ["usual", "running", "answered", "crashed", "paused"];
const SMALL = ["usual", "asked", "nothing"];

type Way = { end?: string; appearance?: Scene["appearance"]; look?: Scene["look"] };

function scenesOf(names: string[], { end = "", appearance = "light", look = USUAL }: Way): Scene[] {
  return Object.entries(CONSOLE_BATCHES)
    .filter(([name]) => names.includes(name))
    .map(([name, batch]) => {
      return {
        name: `stub-console-${name}${end}`,
        appearance,
        subject: "window",
        look,
        window: "console",
        batch,
      };
    });
}

export const scenes: Scene[] = [
  ...scenesOf(Object.keys(CONSOLE_BATCHES), {}),
  ...scenesOf(DARK, { end: "-dark", appearance: "dark" }),
  ...scenesOf(SMALL, { end: "-small", look: SMALLEST }),
];
