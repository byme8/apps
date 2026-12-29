import type { Page } from "../../web/node_modules/@playwright/test";
import { say } from "../checks/app";
import { settle } from "../checks/support/acting";
import { overOf, SMALLEST, WIDE } from "../checks/support/around";
import { DETAILS } from "../pictures/subjects";
import type { Scene } from "../snapshots";

const CARD_KEY = "Meta+Shift+b";

const LOOKS = {
  "": { appearance: "light", look: WIDE },
  "-dark": { appearance: "dark", look: WIDE },
  "-smallest": { appearance: "light", look: SMALLEST },
} as const;

type Shown = { name: string; limits: string; words: string; row?: string };

const SHOWN: Shown[] = [
  { name: "details-limits", limits: "usual", words: "91%", row: "Weekly" },
  { name: "details-limits-low", limits: "low", words: "6%" },
  { name: "details-limits-failed", limits: "fail", words: "Unavailable" },
];

async function talks(page: Page): Promise<void> {
  await say(page, "think");
  await page.getByText("I clear both in the same place").last().waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
}

function scenesOf({ name, limits, words, row }: Shown): Scene[] {
  return Object.entries(LOOKS).map(([end, { appearance, look }]) => ({
    name: `${name}${end}`,
    appearance,
    subject: [DETAILS],
    look,
    start: { env: { HARNESS_FAKE_LIMITS: limits } },
    play: async (page) => {
      const rows = page.getByRole("group", { name: "Usage limits" });

      await talks(page);

      if (look === SMALLEST) {
        await page.keyboard.press(CARD_KEY);
        await overOf(page).waitFor();
      }

      await rows.getByText(words, { exact: true }).waitFor();
      await rows.getByRole("button").last().scrollIntoViewIfNeeded();
      await settle(page);

      if (row !== undefined) {
        await rows.getByRole("button", { name: new RegExp(`^${row}: `) }).hover();
        await page.getByText("Under pace").waitFor();
      }
    },
  }));
}

export const scenes: Scene[] = SHOWN.flatMap(scenesOf);
