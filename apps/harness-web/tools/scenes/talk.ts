import type { Page } from "../../web/node_modules/@playwright/test";
import { prepare, untilNone, wordFaults } from "../checks/every";
import { say } from "../checks/app";
import { panelOf } from "../checks/support/acting";
import type { Words } from "../checks/support/words/wording";
import { EVERY } from "../checks/words";
import type { Scene } from "../snapshots";

const IN_DARK = [
  "reply",
  "edit",
  "tools",
  "tools-open",
  "tools-read",
  "tools-edit",
  "tools-command",
  "command",
  "permissions",
  "questions",
  "crash",
];

const SMALLEST = { width: 480, height: 360 };
const SMALL = ["edit", "questions"];

async function untilShown(page: Page, words: Words, folder: string): Promise<void> {
  const [fault] = await untilNone(() => wordFaults(page, words, folder));

  if (fault !== undefined) {
    throw new Error(fault);
  }
}

function scene(name: string, appearance: Scene["appearance"]): Scene {
  const words = EVERY[name];

  if (!words) {
    throw new Error(`words.ts has no scene ${name}`);
  }

  return {
    name: appearance === "dark" ? `${name}-dark` : name,
    appearance,
    play: async (page, folder) => {
      await prepare(page, words);
      await untilShown(page, words, folder);
    },
  };
}

function small(message: string): Scene {
  return {
    name: `${message}-small`,
    appearance: "light",
    look: SMALLEST,
    play: async (page) => {
      await say(page, message);
      await panelOf(page).waitFor();
    },
  };
}

export const scenes: Scene[] = [
  ...Object.keys(EVERY).map((name) => scene(name, "light")),
  ...IN_DARK.map((name) => scene(name, "dark")),
  ...SMALL.map(small),
];
