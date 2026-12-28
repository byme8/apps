import { mkdirSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { holdData, letDataIn } from "../support/carrier/late";
import {
  messageOf,
  newThread,
  openThread,
  same,
  startAgain,
  threadRow,
  untilOpen,
} from "../support/threads";

const TYPING_MS = 5_000;
const MOST_LOST_MS = 300;

async function holds(page: Page, what: string, wanted: string): Promise<string[]> {
  await settle(page);

  return same(what, await messageOf(page).inputValue(), wanted);
}

async function anotherFolder(page: Page, { room }: App): Promise<string[]> {
  const other = join(room.root, "other");

  mkdirSync(other);
  await messageOf(page).pressSequentially("typed just now");

  const { code } = await startAgain({ folder: other }, room);

  await untilOpen(page, "New thread");

  const faults = [
    ...same("the end of the second start", code, 0),
    ...(await holds(page, "the new draft", "")),
  ];

  await openThread(page, "typed just now");

  return [...faults, ...(await holds(page, "the old draft", "typed just now"))];
}

async function duringSwitch(page: Page): Promise<string[]> {
  await say(page, "Done\nunknown");
  await newThread(page);
  await messageOf(page).pressSequentially("be");

  await threadRow(page, "Done").evaluate((row) => {
    const field = document.querySelector<HTMLTextAreaElement>("main textarea");

    (row as HTMLElement).click();
    field?.focus();
    document.execCommand("insertText", false, "fore");
  });

  await untilOpen(page, "Done,");

  const faults = await holds(page, "the opened thread", "");

  await openThread(page, "before");

  return [...faults, ...(await holds(page, "the draft", "before"))];
}

async function thereAndBack(page: Page): Promise<string[]> {
  await say(page, "Done\nunknown");
  await messageOf(page).pressSequentially("half");
  await newThread(page);
  await messageOf(page).pressSequentially("draft");
  await threadRow(page, "Done").click();
  await threadRow(page, "draft").click();
  await threadRow(page, "Done").click();
  await untilOpen(page, "Done,");

  const faults = await holds(page, "the thread", "half");

  await messageOf(page).focus();
  await page.keyboard.press("ControlOrMeta+z");
  await page.keyboard.press("ControlOrMeta+z");
  await settle(page);

  const undone = await messageOf(page).inputValue();

  faults.push(...("half".startsWith(undone) ? [] : [`undo brought ${JSON.stringify(undone)}`]));
  await openThread(page, "draft");

  return [...faults, ...(await holds(page, "the draft", "draft"))];
}

async function beforeFirstPicture(page: Page): Promise<string[]> {
  await messageOf(page).pressSequentially("kept");
  await settle(page);
  await page.addInitScript(holdData);
  await page.reload();
  await messageOf(page).pressSequentially("early");

  const faults = await holds(page, "the field before", "early");

  await letDataIn(page);
  faults.push(...(await holds(page, "the field after", "kept\nearly")));
  await page.reload();
  await letDataIn(page);

  return [...faults, ...(await holds(page, "the field after a reload", "kept\nearly"))];
}

async function givenBack(page: Page): Promise<string[]> {
  const send = page.locator('button[aria-label="Send"]:enabled');

  await messageOf(page).fill("signin");
  await send.waitFor();

  await send.evaluate((button) => {
    (button as HTMLElement).click();
    document.execCommand("insertText", false, "m");
  });

  await messageOf(page).pressSequentially("eanwhile", { delay: 40 });
  await page.getByRole("button", { name: "Retry", exact: true }).waitFor();

  const faults = await holds(page, "the field", "signin\nmeanwhile");

  await page.reload();
  await messageOf(page).waitFor();

  return [...faults, ...(await holds(page, "the field after a reload", "signin\nmeanwhile"))];
}

async function closedWhileTyping(page: Page): Promise<string[]> {
  await messageOf(page).focus();

  const end = Date.now() + TYPING_MS;

  while (Date.now() < end) {
    await page.keyboard.type("x");
    await page.waitForTimeout(20);
  }

  const typed = (await messageOf(page).inputValue()).length;
  const each = TYPING_MS / typed;

  await page.evaluate(() => window.stop());
  await page.reload();
  await settle(page);

  const lost = (typed - (await messageOf(page).inputValue()).length) * each;

  return lost > MOST_LOST_MS ? [`${Math.round(lost)} ms of typing are lost`] : [];
}

async function oneSecondLater(page: Page): Promise<string[]> {
  await messageOf(page).pressSequentially("a second ago");
  await page.waitForTimeout(1_000);
  await page.reload();
  await messageOf(page).waitFor();

  return holds(page, "the field", "a second ago");
}

const CASES: Case[] = [
  { name: "a second start wants another folder", play: anotherFolder },
  { name: "letters during a switch", play: duringSwitch },
  { name: "there and back at once", play: thereAndBack },
  { name: "letters before the first picture", play: beforeFirstPicture },
  { name: "a message comes back", start: { speed: "real" }, play: givenBack },
  { name: "the page goes in the middle of typing", play: closedWhileTyping },
  { name: "the page goes a second later", play: oneSecondLater },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
