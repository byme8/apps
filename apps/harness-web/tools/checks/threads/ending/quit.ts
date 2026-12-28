import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { type App, type Room, say } from "../../app";
import { settle, untilFocused } from "../../support/acting";
import { helpersOf, untilGone } from "../../support/processes";
import {
  inRoom,
  messageOf,
  newThread,
  openThread,
  rowNames,
  same,
  threadRow,
  until,
  withPage,
} from "../../support/threads";

const QUIT = "ControlOrMeta+q";
const ASKED = "Quit Harness?";
const TYPED = "typed and not sent";
const FIRST_STEP = "Print step 1";
const REPLY = "The list and the cache of its rows disagree";
const WHY = "These threads are still working. Quitting stops them.";

function untilSaved({ data }: Room, words: string): Promise<void> {
  return until(() => readFileSync(join(data, "harness.db")).includes(words), `${words} is saved`);
}

async function twoAtWork(page: Page, room: Room): Promise<void> {
  await say(page, "One\nsteps slow");
  await untilSaved(room, FIRST_STEP);
  await newThread(page);
  await say(page, "Two\nthink @3 fast");
  await untilSaved(room, REPLY);
  await threadRow(page, "One, Fake agent, Working").waitFor();
  await messageOf(page).pressSequentially(TYPED);
}

async function asksAndStops(page: Page, app: App): Promise<string[]> {
  const helpers = await helpersOf(app.pid);
  const dialog = page.getByRole("alertdialog", { name: ASKED });

  await twoAtWork(page, app.room);
  await page.keyboard.press(QUIT);
  await dialog.waitFor();
  await untilFocused(page, "Cancel");

  const said = await dialog.innerText();
  const listed = await dialog.getByRole("listitem").allInnerTexts();

  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "hidden" });
  await app.hear("refuse_quit");
  await settle(page);

  const working = (await rowNames(page)).filter((name) => name.endsWith("Working"));
  const kept = await messageOf(page).inputValue();

  await page.keyboard.press(QUIT);
  await dialog.getByRole("button", { name: "Stop and quit" }).click();

  return [
    ...same("the reason is given", said.includes(WHY), true),
    ...same("the threads named", listed.sort(), ["One — harness-demo", "Two — harness-demo"]),
    ...same("at work after Cancel", working.length, 2),
    ...same("the text after Cancel", kept, TYPED),
    ...same("the end", await app.ended, 0),
    ...(await untilGone(helpers)),
  ];
}

async function atOnce(page: Page, app: App): Promise<string[]> {
  const helpers = await helpersOf(app.pid);

  await messageOf(page).pressSequentially("typed just now");
  await page.keyboard.press(QUIT);

  return [...same("the end", await app.ended, 0), ...(await untilGone(helpers))];
}

async function killed(page: Page, app: App): Promise<string[]> {
  const helpers = await helpersOf(app.pid);

  await twoAtWork(page, app.room);
  await untilSaved(app.room, TYPED);
  await app.kill();

  return untilGone(helpers);
}

async function afterKill(page: Page): Promise<string[]> {
  await messageOf(page).waitFor();
  await settle(page);

  const text = await messageOf(page).inputValue();

  await openThread(page, "One");
  await page.getByText("I run eight commands").waitFor();
  await page.getByText("Cancelled").first().waitFor();

  return [
    ...same("the text", text, TYPED),
    ...same("the threads", (await rowNames(page)).length, 3),
  ];
}

export async function check(browser: Browser): Promise<string[]> {
  const quits = await inRoom((room) => withPage(browser, { room }, asksAndStops));

  const kept = await inRoom(async (room) => {
    const ended = await withPage(browser, { room }, atOnce);

    const again = await withPage(browser, { room, folder: null }, async (page) => {
      await settle(page);

      return same("the text", await messageOf(page).inputValue(), "typed just now");
    });

    return [...ended, ...again];
  });

  const crashed = await inRoom(async (room) => {
    const ended = await withPage(browser, { room }, killed);

    return [...ended, ...(await withPage(browser, { room, folder: null }, afterKill))];
  });

  return [
    ...quits.map((fault) => `two at work: ${fault}`),
    ...kept.map((fault) => `nothing at work: ${fault}`),
    ...crashed.map((fault) => `kill -9: ${fault}`),
  ];
}
