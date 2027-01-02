import type { Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../checks/app";
import { framesIn } from "../../checks/support/pages/shown";
import { sidePanel } from "../../checks/support/panel";
import { type Play, scenesFrom } from "../../pictures/shown";
import { DETAILS, DIALOG } from "../../pictures/subjects";
import type { Scene } from "../../snapshots";

const NAME = "Release steps";
const FIELD = `:is(${DIALOG}):has(input[maxlength="60"])`;
const PIN = '[aria-label="Pin the response"][aria-expanded="true"]';
const HEAD = "[data-side-panel] header";
const TEXT = "[data-side-panel] .markdown";

async function field(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Pin the response" }).last().click();
  await page.locator('input[id]:focus[maxlength="60"]').waitFor();
}

const naming: Play = async (page) => {
  await say(page, "note-to-pin");
  await untilIdle(page, "to keep these steps at hand");
  await field(page);
};

const refused: Play = async (page) => {
  await both(page);
  await say(page, "think");
  await untilIdle(page, "so that they cannot differ again");
  await field(page);
  await page.getByRole("textbox", { name: "Name of the note" }).fill(NAME);
  await page.keyboard.press("Enter");
  await page.getByText("A note has that name.").waitFor();
};

const both: Play = async (page) => {
  await say(page, "page-to-pin");
  await untilIdle(page, "to keep it at hand");
  await page.waitForLoadState("networkidle");
  await framesIn(page, "conversation").last().hover();
  await page.getByRole("button", { name: "Pin", exact: true }).last().click();
  await naming(page);
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: `Note ${NAME}` }).waitFor();
};

const opened: Play = async (page) => {
  await both(page);
  await page.getByRole("button", { name: `Note ${NAME}` }).click();
  await sidePanel(page).getByText("has to be in the keychain").waitFor();
};

export const scenes: Scene[] = scenesFrom({
  "pins-notes-name": { subject: [FIELD, PIN], play: naming },
  "pins-notes-refused": { subject: [FIELD], play: refused },
  "pins-notes-card": { subject: [DETAILS], play: both, isDarkToo: true },
  "pins-notes-panel": { subject: [HEAD, TEXT], play: opened },
});
