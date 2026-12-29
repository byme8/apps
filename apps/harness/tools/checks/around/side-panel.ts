import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { cardOf, is, overOf, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { inRoom, untilOpen, withPage } from "../support/threads";

const KEY = "Meta+Shift+b";
const LEAST = 320;
const USUAL = 448;
const LEFT_BESIDE = 360;
const MIDDLE = { width: 900, height: 700 };

function panelIn(page: Page): Locator {
  return page.getByRole("complementary", { name: "Compacted context" });
}

function edgeOf(page: Page): Locator {
  return page.getByRole("separator", { name: "Width of the compacted context" });
}

async function openPanel(page: Page): Promise<void> {
  await page.locator('[data-divider="compaction"]').getByRole("button").click();
  await panelIn(page).waitFor();
  await settle(page);
}

async function compacted(page: Page): Promise<void> {
  await say(page, "compacting");
  await untilIdle(page, "I go on with the summary");
}

async function widthOf(page: Page): Promise<number> {
  return Math.round((await panelIn(page).boundingBox())?.width ?? 0);
}

async function dragTo(page: Page, x: number): Promise<number> {
  const box = await edgeOf(page).boundingBox();

  if (!box) {
    throw new Error("the panel has no edge");
  }

  await page.mouse.move(box.x, 400);
  await page.mouse.down();
  await page.mouse.move(x, 400, { steps: 4 });
  await page.mouse.up();
  await settle(page);

  return widthOf(page);
}

async function beside(page: Page): Promise<string[]> {
  await compacted(page);

  const card = () => cardOf(page).count();
  const panel = () => panelIn(page).count();
  const faults = await is("the card at first", card, 1);

  await openPanel(page);
  faults.push(...(await is("no card beside the panel", card, 0)));
  await page.keyboard.press("Escape");
  faults.push(...(await is("the card after Escape", card, 1)));

  await openPanel(page);
  await page.getByRole("button", { name: "Thread details", exact: true }).click();
  faults.push(...(await is("the button closes the panel", panel, 0)));
  faults.push(...(await is("the button shows the card", card, 1)));

  await page.keyboard.press(KEY);
  faults.push(...(await is("the card is hidden", card, 0)));
  await openPanel(page);
  await page.keyboard.press("Escape");
  faults.push(...(await is("a hidden card stays hidden", card, 0)));
  await openPanel(page);
  await page.keyboard.press(KEY);
  faults.push(...(await is("the key closes the panel", panel, 0)));

  return [...faults, ...(await is("the key shows a hidden card", card, 1))];
}

async function over(page: Page): Promise<string[]> {
  await compacted(page);
  await openPanel(page);
  await page.keyboard.press(KEY);
  await overOf(page).waitFor();
  await settle(page);

  const faults = await is("no panel under the card", () => panelIn(page).count(), 0);

  faults.push(...(await is("the card stays", () => overOf(page).count(), 1)));
  await page.keyboard.press("Escape");

  return [...faults, ...(await is("Escape closes the card", () => overOf(page).count(), 0))];
}

async function width(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    let wide = 0;

    const dragged = await withPage(browser, { room, look: WIDE }, async (page) => {
      await compacted(page);
      await openPanel(page);

      const main = await page.locator("main").boundingBox();
      const faults = await is("the usual width", () => widthOf(page), USUAL);

      faults.push(...(await is("the least", () => dragTo(page, WIDE.width - 20), LEAST)));

      const most = (main?.width ?? 0) - LEFT_BESIDE;

      faults.push(...(await is("the most", () => dragTo(page, 20), Math.round(most))));
      await edgeOf(page).dblclick();
      faults.push(...(await is("a double click", () => widthOf(page), USUAL)));
      wide = await dragTo(page, WIDE.width - 560);
      faults.push(...(await is("follows the pointer", () => Math.abs(wide - 560) <= 2, true)));
      await page.keyboard.press("Escape");
      await openPanel(page);

      return [...faults, ...(await is("open again", () => widthOf(page), wide))];
    });

    const again = await withPage(browser, { room, folder: null, look: WIDE }, async (page) => {
      await untilOpen(page, "Compacting");
      await openPanel(page);

      return is("after a restart", () => widthOf(page), wide);
    });

    return [...dragged, ...again];
  });
}

const CASES: Case[] = [
  { name: "beside", look: WIDE, play: beside },
  { name: "over at 900", look: MIDDLE, play: over },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const kept = await width(browser);

  return [...played, ...kept.map((fault) => `width: ${fault}`)];
}
