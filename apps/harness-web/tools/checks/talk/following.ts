import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { isInView, replyOf, rowOf, settle, topOf } from "../support/acting";
import { type Case, playAll } from "../support/cases";

const MOST_MOVED = 1;
const UP = -500;
const MEASURES = 12;
const BETWEEN_MS = 250;
const LAST_OF_LONG = "Reply 200";
const QUIET_MS = 1_000;
const ASKED_TIMES = 6;
const EDIT = "Edit src/list/scroll.rs";

async function wheel(page: Page, way: number): Promise<void> {
  await page.mouse.move(650, 200);
  await page.mouse.wheel(0, way);
  await settle(page);
}

async function moved(page: Page, row: Locator, before: number): Promise<string[]> {
  let furthest = 0;

  for (let measure = 0; measure < MEASURES; measure += 1) {
    furthest = Math.max(furthest, Math.abs((await topOf(row)) - before));
    await page.waitForTimeout(BETWEEN_MS);
  }

  return furthest > MOST_MOVED ? [`the row moved by ${Math.round(furthest)} px`] : [];
}

function lastNumber(page: Page): Promise<number> {
  return page.evaluate(() => {
    const rows = [...document.querySelectorAll<HTMLElement>("[data-entry]")];

    return Math.max(...rows.map(({ dataset }) => Number(dataset.entry)));
  });
}

function heightOf(page: Page): Promise<number> {
  return page.evaluate(() => {
    const inside = document.querySelectorAll('[data-testid="conversation"] *');

    return Math.max(...[...inside].map(({ scrollHeight }) => scrollHeight));
  });
}

async function staysUp(page: Page): Promise<string[]> {
  await say(page, "long");

  while ((await lastNumber(page)) < 18) {
    await page.waitForTimeout(BETWEEN_MS);
  }

  const wasFollowed = await isInView(page.locator(`[data-entry="${await lastNumber(page)}"]`));

  await wheel(page, UP);

  const row = page.locator("[data-entry]").filter({ hasText: /Reply \d+/ });

  const shown = await row.evaluateAll((all) => {
    return all.findIndex((one) => one.getBoundingClientRect().top > 100);
  });

  const key = await row.nth(shown).getAttribute("data-entry");
  const kept = page.locator(`[data-entry="${key}"]`);
  const height = await heightOf(page);
  const faults = await moved(page, kept, await topOf(kept));
  const isGrown = (await heightOf(page)) > height;

  return [
    ...(wasFollowed ? [] : ["the end was not followed before"]),
    ...(isGrown ? [] : ["nothing came while it was scrolled up"]),
    ...faults,
  ];
}

async function longFirst(page: Page): Promise<void> {
  await say(page, "long");
  await untilIdle(page, LAST_OF_LONG);
}

async function sending(page: Page): Promise<string[]> {
  await longFirst(page);
  await wheel(page, UP * 2);
  await say(page, "think");
  await untilIdle(page, "I clear both in the same place");
  await settle(page);

  const isFollowed = await isInView(replyOf(page, "I clear both in the same place"));

  return isFollowed ? [] : ["the end is not in view after a message was sent"];
}

async function answering(page: Page): Promise<string[]> {
  await longFirst(page);
  await say(page, "edit");
  await page.getByRole("button", { name: "Yes", exact: true }).waitFor();
  await wheel(page, UP * 2);
  await page.getByRole("button", { name: "Yes", exact: true }).click();
  await untilIdle(page, "Done. The list no longer jumps");
  await settle(page);

  const isFollowed = await isInView(replyOf(page, "Done. The list no longer jumps"));

  return isFollowed ? [] : ["the end is not in view after an answer"];
}

async function asking(page: Page): Promise<string[]> {
  await longFirst(page);
  await page.waitForTimeout(QUIET_MS);
  await say(page, "edit");
  await page.getByRole("button", { name: "Yes", exact: true }).waitFor();
  await page.waitForTimeout(QUIET_MS);

  const row = page.locator("[data-entry]").getByText(EDIT).last();
  const isFollowed = (await row.count()) > 0 && (await isInView(row));

  return isFollowed ? [] : ["the row that asks is not in view, though nobody scrolled"];
}

async function unfolding(page: Page): Promise<string[]> {
  await longFirst(page);
  await say(page, "edit");
  await page.getByRole("button", { name: "Yes", exact: true }).waitFor();
  await settle(page);

  const row = rowOf(page, EDIT);
  const before = await topOf(row);

  await row.click();

  const opened = await moved(page, row, before);

  await row.click();

  const closed = await moved(page, row, before);

  return [
    ...opened.map((fault) => `opened, ${fault}`),
    ...closed.map((fault) => `closed, ${fault}`),
  ];
}

async function whileRunForms(page: Page): Promise<string[]> {
  await say(page, "long fast");
  await untilIdle(page, LAST_OF_LONG);
  await say(page, "tools");

  const row = rowOf(page, "Read src/list/scroll.rs");

  await row.waitFor();
  await settle(page);

  await row.click();

  const faults = await moved(page, row, await topOf(row));
  const isOpen = (await row.getAttribute("aria-expanded")) === "true";

  await page.getByRole("button", { name: /^Read 1 file, changed/ }).waitFor();

  return [...faults, ...(isOpen ? [] : ["the row did not stay open in its run"])];
}

const CASES: Case[] = [
  { name: "scrolled up while an answer streams", start: { speed: "real" }, play: staysUp },
  { name: "a message is sent", play: sending },
  { name: "a request is answered", play: answering },
  ...Array.from({ length: ASKED_TIMES }, (_, at) => ({
    name: `a request comes, time ${at + 1}`,
    play: asking,
  })),
  { name: "the last row is unfolded", play: unfolding },
  { name: "a run forms around an open row", start: { speed: "real" }, play: whileRunForms },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
