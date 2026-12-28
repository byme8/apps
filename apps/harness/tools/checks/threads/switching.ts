import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { isInView, replyOf, rowOf, settle, topOf } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { newThread, openThread, same, untilOpen } from "../support/threads";

const LAST_OF_LONG = "Reply 200";
const UP = -3_000;
const MOST_MOVED = 2;
const READ = "Read src/list/scroll.rs";
const RUN = /^Read 1 file, changed 3 files/;

async function firstInView(page: Page): Promise<Locator> {
  const rows = page.locator('[data-entry][data-kind="text"]');

  for (const row of await rows.all()) {
    if (await isInView(row)) {
      return page.locator(`[data-entry="${await row.getAttribute("data-entry")}"]`);
    }
  }

  throw new Error("no whole row is in view");
}

async function twoLong(page: Page): Promise<void> {
  await say(page, "One\nlong");
  await untilIdle(page, LAST_OF_LONG);
  await newThread(page);
  await say(page, "Two\nlong");
  await untilIdle(page, LAST_OF_LONG);
}

async function keepsPlaces(page: Page): Promise<string[]> {
  await twoLong(page);
  await page.mouse.move(700, 300);
  await page.mouse.wheel(0, UP);
  await settle(page);

  const row = await firstInView(page);
  const before = await topOf(row);
  const text = await row.innerText();
  const faults: string[] = [];

  await openThread(page, "One");
  await settle(page);
  faults.push(...((await isInView(replyOf(page, LAST_OF_LONG))) ? [] : ["One is not at its end"]));

  for (const time of ["first", "second"]) {
    await openThread(page, "Two");
    await settle(page);
    faults.push(...same(`the row read, the ${time} time`, await row.innerText(), text));

    const moved = Math.abs((await topOf(row)) - before);

    faults.push(...(moved > MOST_MOVED ? [`${time} time, moved by ${Math.round(moved)} px`] : []));
    await openThread(page, "One");
    await settle(page);
  }

  return faults;
}

async function keepsOpenRows(page: Page): Promise<string[]> {
  await say(page, "Work\ntools");
  await page.getByRole("button", { name: RUN }).click();
  await rowOf(page, READ).click();
  await page.getByText("pub struct").first().waitFor();
  await newThread(page);
  await say(page, "Other\ntools");
  await page.getByRole("button", { name: RUN }).waitFor();
  await settle(page);

  const others = await page.locator("[data-entry]").getByRole("button", { expanded: true }).count();

  await openThread(page, "Work");
  await page.getByText("pub struct").first().waitFor();

  const isOpen = await rowOf(page, READ).getAttribute("aria-expanded");

  return [...same("open rows of the other thread", others, 0), ...same("the row", isOpen, "true")];
}

async function untilLoaded(page: Page): Promise<void> {
  await page.locator("iframe").waitFor();

  for (const frame of page.frames()) {
    await frame.waitForLoadState("load");
  }

  await settle(page);
}

async function keepsFrames(page: Page): Promise<string[]> {
  const heightOfFrame = (): Promise<number> => {
    return page.locator("iframe").evaluate((frame) => (frame as HTMLElement).offsetHeight);
  };

  await say(page, "Chart\npage");
  await untilIdle(page, "one slow build does not move a bar");
  await untilLoaded(page);

  const chart = await heightOfFrame();

  await newThread(page);
  await say(page, "Blocked\npage-blocked");
  await untilIdle(page, "This page tried to load from");
  await untilLoaded(page);

  const blocked = await heightOfFrame();

  await openThread(page, "Chart");
  await page.locator("iframe").waitFor();

  const again = await heightOfFrame();

  await untilLoaded(page);

  return [
    ...same("the height of the first frame", again, chart),
    ...same("the frames in the thread", await page.locator("iframe").count(), 1),
    ...same("the note under the page", await page.getByText("tried to load from").count(), 0),
    ...(blocked === chart ? ["the two pages are of one height, so nothing is proved"] : []),
  ];
}

async function lastTen(page: Page): Promise<string[]> {
  await say(page, "First\nlong");
  await untilIdle(page, LAST_OF_LONG);
  await page.mouse.move(700, 300);
  await page.mouse.wheel(0, UP);
  await settle(page);

  for (let at = 1; at <= 10; at += 1) {
    await newThread(page);
    await say(page, `Number ${at}\nunknown`);
    await untilOpen(page, `Number ${at}`);
  }

  await openThread(page, "First");
  await settle(page);

  const isAtEnd = await isInView(replyOf(page, LAST_OF_LONG));

  return isAtEnd ? [] : ["the eleventh thread is not at its end"];
}

const CASES: Case[] = [
  { name: "the place in each thread", play: keepsPlaces },
  { name: "open rows", play: keepsOpenRows },
  { name: "pages", play: keepsFrames },
  { name: "more than ten threads", play: lastTen },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
