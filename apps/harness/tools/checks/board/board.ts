import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { inApp, makeRoom, openPage, removeRoom, say } from "../app";
import { panelOf, settle } from "../support/acting";
import { is } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { BESIDE, messageOf, newThread, threadRow } from "../support/threads";

const STEPS = 8;

function cardOf(page: Page, title: string): Locator {
  return page.locator("[data-card]").filter({ has: page.getByText(title, { exact: true }) });
}

function inColumn(page: Page, column: string, title: string): Locator {
  return page.locator(`[data-column=${column}]`).locator(cardOf(page, title));
}

function shown(part: Locator): () => Promise<boolean> {
  return () => part.isVisible();
}

function sidebar(page: Page): Locator {
  return page.getByRole("complementary", { name: "Threads" });
}

async function pressApparatus(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Apparatus", exact: true }).click();
}

async function threeThreads(page: Page): Promise<void> {
  await say(page, "Ends\nthink real");
  await threadRow(page, "Ends").waitFor();
  await newThread(page);
  await say(page, "Asks\npermissions");
  await panelOf(page).waitFor();
  await newThread(page);
  await say(page, "Fails\nerror");
  await threadRow(page, "Fails, Fake agent, Failed").waitFor();
  await pressApparatus(page);
  await cardOf(page, "Fails").waitFor();
}

async function dragTo(page: Page, title: string, column: string): Promise<void> {
  await cardOf(page, title).scrollIntoViewIfNeeded();

  const from = await cardOf(page, title).boundingBox();
  const to = await page.locator(`[data-column=${column}]`).boundingBox();

  if (!from || !to) {
    throw new Error(`no card ${title} or no column ${column}`);
  }

  await page.mouse.move(from.x + 30, from.y + 15);
  await page.mouse.down();
  await page.mouse.move(from.x + 60, from.y + 40, { steps: STEPS });
  await page.mouse.move(to.x + to.width / 2, from.y + 80, { steps: STEPS });
  await page.mouse.up();
  await settle(page);
}

async function demo(page: Page): Promise<string[]> {
  await threeThreads(page);

  const faults = await is("the sidebar with the mode on", shown(sidebar(page)), false);

  await inColumn(page, "needsYou", "Asks").waitFor();
  await inColumn(page, "needsYou", "Fails").waitFor();
  await dragTo(page, "Asks", "done");
  await inColumn(page, "needsYou", "Asks").waitFor();
  await dragTo(page, "Fails", "working");
  await inColumn(page, "needsYou", "Fails").waitFor();
  await dragTo(page, "Fails", "done");
  await inColumn(page, "done", "Fails").waitFor();

  await cardOf(page, "Ends").locator("[data-opens]").click();
  await messageOf(page).waitFor();
  await page.keyboard.press("Escape");
  await inColumn(page, "done", "Ends").waitFor();
  await page.getByRole("button", { name: "Settle Ends", exact: true }).click();
  await cardOf(page, "Ends").waitFor({ state: "detached" });

  await pressApparatus(page);
  await sidebar(page).waitFor();

  return faults;
}

async function keys(page: Page): Promise<string[]> {
  await threeThreads(page);

  const focused = (title: string) => cardOf(page, title).locator("[data-opens]:focus");

  await cardOf(page, "Asks").locator("[data-opens]").focus();
  await page.keyboard.press("End");
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowDown");

  const faults = await is("one card has the focus", () => hasOne(page), true);

  await cardOf(page, "Asks").locator("[data-opens]").focus();
  await page.keyboard.press("Enter");
  await panelOf(page).waitFor();
  await page.keyboard.press("Escape");
  await focused("Asks").waitFor();

  return faults;
}

async function hasOne(page: Page): Promise<boolean> {
  return (await page.locator("[data-opens]:focus").count()) === 1;
}

async function restarts(browser: Browser): Promise<string[]> {
  const room = makeRoom();

  const on = async (start: object, play: (page: Page) => Promise<void>): Promise<string[]> =>
    inApp({ room, ...start }, async (app) => {
      const { page, faults, close } = await openPage(browser, app, BESIDE);

      await play(page);
      await close();

      return faults;
    });

  try {
    const before = await on({}, threeThreads);

    const after = await on({ folder: null }, async (page) => {
      await inColumn(page, "needsYou", "Asks").getByText("Stopped", { exact: true }).waitFor();
      await inColumn(page, "needsYou", "Fails").waitFor();
    });

    return [...before, ...after].map((fault) => `over a restart: ${fault}`);
  } finally {
    removeRoom(room);
  }
}

const CASES: Case[] = [
  { name: "the demo", play: demo },
  { name: "the keys", play: keys },
];

export async function check(browser: Browser): Promise<string[]> {
  return [...(await playAll(browser, CASES)), ...(await restarts(browser))];
}
