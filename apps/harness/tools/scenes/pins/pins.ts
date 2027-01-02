import type { Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../checks/app";
import { SMALLEST } from "../../checks/support/around";
import { framesIn } from "../../checks/support/pages/shown";
import { sidePanel } from "../../checks/support/panel";
import { type Play, scenesFrom } from "../../pictures/shown";
import { DETAILS } from "../../pictures/subjects";
import type { Scene } from "../../snapshots";

async function shownAndPinned(page: Page, prompt: string, words: string): Promise<void> {
  await say(page, prompt);
  await untilIdle(page, words);
  await page.waitForLoadState("networkidle");
  await framesIn(page, "conversation").last().hover();
  await page.getByRole("button", { name: "Pin", exact: true }).last().click();
}

const pinned: Play = async (page) => {
  await shownAndPinned(page, "page", "one slow build does not move a bar");
  await shownAndPinned(page, "page-to-pin", "to keep it at hand");
};

const opened: Play = async (page) => {
  await pinned(page);

  const row = page.getByRole("button", { name: /^Page Project map/ });

  if (page.viewportSize()?.width === SMALLEST.width) {
    await page
      .getByRole("button", { name: /details/i })
      .first()
      .click();
  }

  await row.click();

  await sidePanel(page)
    .locator("iframe")
    .contentFrame()
    .getByRole("heading", { name: "list.rs" })
    .waitFor();
};

const PANEL = "main aside:has(iframe)";

const narrow = [false, true].map((isDark): Scene => ({
  name: isDark ? "pins-narrow-dark" : "pins-narrow",
  appearance: isDark ? "dark" : "light",
  subject: "window",
  look: SMALLEST,
  moves: true,
  play: opened,
}));

export const scenes: Scene[] = [
  ...scenesFrom({
    "pins-card": { subject: [DETAILS], play: pinned, isDarkToo: true },
    "pins-panel": { subject: [PANEL], play: opened, isDarkToo: true },
  }),
  ...narrow,
];
