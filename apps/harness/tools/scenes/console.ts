import { mkdirSync } from "node:fs";

import { inScene } from "../checks/support/console/desk";
import { CONSOLE_SCENES, type ConsoleScene } from "../checks/support/console/scenes";
import type { Scene } from "../snapshots";

const FOLDER = "/tmp/harness-web-demo";
const SCALE = 2;

function sameTime(times: Element[]): void {
  for (const time of times) {
    time.textContent = "10:00:00";
  }
}

function scene([name, shown]: [string, ConsoleScene]): Scene {
  const look = { ...shown.look, scale: SCALE };

  return {
    name,
    appearance: shown.isDark ? "dark" : "light",
    take: async (browser, keep) => {
      mkdirSync(FOLDER, { recursive: true });

      const sharp = { ...shown, look };

      const kept = await inScene({ browser, folder: FOLDER }, sharp, async ({ opened }) => {
        await opened.page.locator("main .tabular-nums").evaluateAll(sameTime);

        return keep(opened);
      });

      return kept.told;
    },
  };
}

export const scenes: Scene[] = Object.entries(CONSOLE_SCENES).map(scene);
