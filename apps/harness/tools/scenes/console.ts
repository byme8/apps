import { mkdirSync, rmSync } from "node:fs";

import { inScene } from "../checks/support/console/desk";
import { CONSOLE_SCENES, type ConsoleScene } from "../checks/support/console/scenes";
import { type Subject } from "../pictures/subjects";
import type { Scene } from "../snapshots";

const FOLDER = "/tmp/harness-web-demo";
const SCALE = 2;

const TALL = { height: 1100 };
const LONG_FORMS = ["console-edit", "console-question"];

const PARTS: Record<string, Subject> = {
  "console-thread-scenarios": ['[data-part="scenarios"]'],
  "console-playing": ['[data-part="scenarios"]'],
  "console-edit": ['[data-part="act"]'],
  "console-question": ['[data-part="act"]'],
  "console-plan": ['[data-part="act"]'],
  "console-endings": ["main > :last-child"],
  "console-asked": ['[data-part="running"]'],
  "console-asked-small": ['[data-part="running"]'],
  "console-save": ['[data-part="log"]'],
};

function sameTime(times: Element[]): void {
  for (const time of times) {
    time.textContent = "10:00:00";
  }
}

function scene([name, shown]: [string, ConsoleScene]): Scene {
  const taller = LONG_FORMS.includes(name) ? TALL : {};
  const look = { ...shown.look, ...taller, scale: SCALE };

  return {
    name,
    appearance: shown.isDark ? "dark" : "light",
    subject: PARTS[name] ?? "window",
    take: async (browser, keep) => {
      rmSync(FOLDER, { recursive: true, force: true });
      mkdirSync(FOLDER, { recursive: true });

      const sharp = { ...shown, look };

      const kept = await inScene({ browser, folder: FOLDER }, sharp, async ({ opened }) => {
        await opened.page.mouse.move(0, 0);
        await opened.page.locator("main .tabular-nums").evaluateAll(sameTime);

        return keep(opened);
      });

      return kept.told;
    },
  };
}

export const scenes: Scene[] = Object.entries(CONSOLE_SCENES).map(scene);
