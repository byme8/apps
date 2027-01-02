import { rmSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { untilFocused } from "../support/acting";
import { BESIDE, inRoom, openThread, same, withPage } from "../support/threads";

const FIRST = "Enlarge Image 1";
const SECOND = "Enlarge Image 2";

async function untilDrawn(page: Page, name: string): Promise<void> {
  const image = page.getByRole("button", { name }).first().locator("img");

  await image.waitFor();
  await image.evaluate((shown: HTMLImageElement) => shown.decode());
}

async function enlarges(page: Page): Promise<string[]> {
  const enlarged = page.getByRole("dialog", { name: "Image 1" });

  await page.getByRole("button", { name: FIRST }).click();
  await enlarged.waitFor();

  const width = await enlarged.getByRole("img").evaluate(async (shown: HTMLImageElement) => {
    await shown.decode();

    return shown.naturalWidth;
  });

  await page.keyboard.press("Escape");
  await enlarged.waitFor({ state: "detached" });
  await untilFocused(page, FIRST);
  await page.getByRole("button", { name: FIRST }).click();
  await enlarged.waitFor();
  await page.mouse.click(30, 500);
  await enlarged.waitFor({ state: "detached" });

  return same("the width of the enlarged picture", width, 900);
}

async function unfolds(page: Page): Promise<string[]> {
  await page.getByRole("button", { name: "Read 2 files" }).click();
  await page.getByRole("button", { name: "Read shots/after.png, done" }).click();
  await page.getByText("shots/after.png").last().waitFor();

  const pictures = await page.getByRole("button", { name: FIRST }).count();
  const hidden = await page.getByText("Not shown here").count();

  return [...same("one picture under each row", pictures, 2), ...same("hidden", hidden, 0)];
}

async function staysEnlarged(page: Page): Promise<string[]> {
  await say(page, "look slow");
  await page.getByRole("button", { name: /shots\/after\.png/ }).waitFor();
  await page.getByRole("button", { name: FIRST }).first().click();

  const enlarged = page.getByRole("dialog", { name: "Image 1" });

  await enlarged.waitFor();
  await page.getByText("The bars are cut off").waitFor({ state: "attached" });

  const faults = same("still enlarged after the turn", await enlarged.isVisible(), true);

  await page.keyboard.press("Escape");
  await enlarged.waitFor({ state: "detached" });
  await untilFocused(page, FIRST);

  return faults;
}

export function check(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const working = await inRoom((other) => withPage(browser, { room: other }, staysEnlarged));

    const first = await withPage(browser, { room }, async (page) => {
      await say(page, "look");
      await page.getByText("The bars are cut off").waitFor();
      await untilDrawn(page, FIRST);
      await untilDrawn(page, SECOND);

      return enlarges(page);
    });

    rmSync(join(room.folder, "shots"), { recursive: true, force: true });

    const again = await withPage(browser, { room, look: BESIDE }, async (page) => {
      await openThread(page, "Look");
      await untilDrawn(page, FIRST);
      await untilDrawn(page, SECOND);

      return unfolds(page);
    });

    return [...working, ...first, ...again];
  });
}
