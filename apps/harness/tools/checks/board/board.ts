import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { inApp, makeRoom, openPage, removeRoom, say } from "../app";
import { panelOf, settle, tabTo, untilFocused } from "../support/acting";
import { is } from "../support/around";
import { cardOf, dragTo, inColumn, openerOf } from "../support/board/acting";
import { type Case, playAll } from "../support/cases";
import { BESIDE, messageOf, newThread, threadRow } from "../support/threads";
import { forking, withoutForking } from "./forking";
import { going } from "./going";
import { inLanes } from "./lanes";
import { moving } from "./moving";
import { waiting } from "./waiting";

async function threeThreads(page: Page): Promise<void> {
  await say(page, "Ends\nsort-unclear");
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

async function pressApparatus(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Apparatus", exact: true }).click();
}

async function demo(page: Page): Promise<string[]> {
  await threeThreads(page);

  const sidebar = page.getByRole("complementary", { name: "Threads" });
  const faults = await is("the sidebar with the mode on", () => sidebar.isVisible(), false);

  await inColumn(page, "needsYou", "Asks").waitFor();
  await inColumn(page, "needsYou", "Fails").waitFor();
  await dragTo(page, "Asks", "done");
  await inColumn(page, "needsYou", "Asks").waitFor();
  await dragTo(page, "Fails", "working");
  await inColumn(page, "needsYou", "Fails").waitFor();

  await openerOf(page, "Ends").click();
  await messageOf(page).waitFor();
  await page.keyboard.press("Escape");
  await settle(page);
  await inColumn(page, "needsYou", "Ends").getByText("Reply", { exact: true }).waitFor();
  await cardOf(page, "Ends").hover();
  await page.getByRole("button", { name: "Settle Ends", exact: true }).click();
  await cardOf(page, "Ends").waitFor({ state: "detached" });

  await pressApparatus(page);
  await sidebar.waitFor();

  return faults;
}

async function keys(page: Page): Promise<string[]> {
  await threeThreads(page);
  await openerOf(page, "Asks").focus();
  await page.keyboard.press("End");
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowDown");

  const hasOne = async () => (await page.locator("[data-opens]:focus").count()) === 1;
  const faults = await is("one card has the focus", hasOne, true);

  await openerOf(page, "Asks").focus();
  await page.keyboard.press("Enter");
  await panelOf(page).waitFor();
  await page.keyboard.press("Escape");
  await untilFocused(page, /^Permission, Asks/);

  return faults;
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
    const before = await on({}, async (page) => {
      await threeThreads(page);
      await dragTo(page, "Ends", "parked");
      await inColumn(page, "parked", "Ends").waitFor();
    });

    const after = await on({ folder: null }, async (page) => {
      await inColumn(page, "ready", "Asks").getByText("Harness was closed.").waitFor();
      await inColumn(page, "needsYou", "Fails").waitFor();
      await inColumn(page, "parked", "Ends").waitFor();
      await openerOf(page, "Asks").focus();
      await tabTo(page, "Go: Asks");
      await page.keyboard.press("Enter");
      await openerOf(page, "Asks").click();
      await page.getByText("Go on.", { exact: true }).waitFor();
    });

    return [...before, ...after].map((fault) => `over a restart: ${fault}`);
  } finally {
    removeRoom(room);
  }
}

const CASES: Case[] = [
  { name: "the demo", play: demo },
  { name: "the keys", play: keys },
  ...moving,
  ...going,
  ...inLanes,
  ...waiting,
  ...forking,
];

export async function check(browser: Browser): Promise<string[]> {
  return [
    ...(await playAll(browser, CASES)),
    ...(await restarts(browser)),
    ...(await withoutForking(browser)),
  ];
}
