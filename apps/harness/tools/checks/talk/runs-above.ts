import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle, topOf } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { same } from "../support/threads";

const RUN = /^Read 1 file, changed/;
const READ = /^Those were all of them\./;
const UPPER_EDGE = 40;
const MOST_MOVED = 1;
const MEASURES = 10;
const BETWEEN_MS = 60;

async function furthest(page: Page, row: Locator, before: number): Promise<number> {
  let found = 0;

  for (let measure = 0; measure < MEASURES; measure += 1) {
    found = Math.max(found, Math.abs((await topOf(row)) - before));
    await page.waitForTimeout(BETWEEN_MS);
  }

  return found;
}

async function scrollBy(page: Page, by: number): Promise<void> {
  await page.mouse.move(650, 200);
  await page.mouse.wheel(0, by);
  await settle(page);
}

async function start(page: Page): Promise<{ run: Locator; read: Locator }> {
  await say(page, "long fast");
  await untilIdle(page, "Reply 200");
  await say(page, "tools");

  const run = page.getByRole("button", { name: RUN });
  const read = page.locator('[data-entry][data-kind="text"]').getByText(READ);

  await run.waitFor();
  await untilIdle(page, "Those were all of them.");
  await say(page, "long fast");
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await settle(page);

  while (!(await read.isVisible()) || !(await run.isVisible())) {
    await scrollBy(page, -400);
  }

  return { run, read };
}

async function folding(page: Page, top: number): Promise<string[]> {
  const { run, read } = await start(page);

  await run.click();
  await settle(page);

  const isOpen = await run.getAttribute("aria-expanded");

  await run.focus();
  await scrollBy(page, (await topOf(run)) - top);

  const at = await topOf(run);
  const before = await topOf(read);

  await page.keyboard.press("Enter");

  const folded = await furthest(page, read, before);
  const isFolded = await page.locator("*:focus").getAttribute("aria-expanded");

  return [
    ...same("the run was open", isOpen, "true"),
    ...same("the run is folded", isFolded, "false"),
    ...same("the run is above the view", at < UPPER_EDGE, true),
    ...same("the text is in the view", before > UPPER_EDGE, true),
    ...(folded > MOST_MOVED ? [`folding moved the text by ${Math.round(folded)} px`] : []),
  ];
}

const CASES: Case[] = [
  { name: "its calls are cut by the upper edge", play: (page) => folding(page, 0) },
  { name: "its calls are above the view", play: (page) => folding(page, -300) },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
