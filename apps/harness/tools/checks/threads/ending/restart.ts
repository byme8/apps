import { rmSync } from "node:fs";

import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { type Room, say, untilIdle } from "../../app";
import { settle } from "../../support/acting";
import {
  BESIDE,
  inRoom,
  messageOf,
  newThread,
  openThread,
  rowNames,
  same,
  untilOpen,
  withPage,
} from "../../support/threads";

const ANSWER = "I am a fake agent and play scenarios";

async function three(page: Page): Promise<string[]> {
  for (const title of ["A", "B", "C"]) {
    await say(page, `${title}\nunknown`);
    await untilIdle(page, ANSWER);
    await messageOf(page).pressSequentially(`for ${title}`);
    await newThread(page);
  }

  await messageOf(page).pressSequentially("a draft");
  await openThread(page, "B");
  await settle(page);

  return [];
}

async function asLeft(page: Page): Promise<string[]> {
  await untilOpen(page, "B");
  await page.getByText(ANSWER).waitFor();

  const faults = same("the text of the open one", await messageOf(page).inputValue(), "for B");

  const kept: [string, string][] = [
    ["A", "for A"],
    ["C", "for C"],
    ["a draft", "a draft"],
  ];

  for (const [title, text] of kept) {
    await openThread(page, title);
    await settle(page);
    faults.push(...same(`the text of ${title}`, await messageOf(page).inputValue(), text));
  }

  await openThread(page, "A");
  await openThread(page, "C");
  await page.keyboard.press("Delete");
  await page.getByRole("button", { name: "Remove", exact: true }).click();
  await untilOpen(page, "A");

  return faults;
}

async function removesAll(page: Page): Promise<string[]> {
  await untilOpen(page, "A");

  for (let left = (await rowNames(page)).length - 1; left > 0; left -= 1) {
    await page.locator('[data-row^="t:"]').first().focus();
    await page.keyboard.press("Delete");
    await page.getByRole("button", { name: /^(Remove|Discard)$/ }).click();
    await settle(page);
  }

  return [];
}

async function nothingOpen(page: Page): Promise<string[]> {
  const button = page.locator("main").getByRole("button", { name: "New thread" });

  await button.waitFor();

  const names = await page.getByRole("treeitem").count();

  return same("the rows", names, 0);
}

async function folderGone(browser: Browser, room: Room): Promise<string[]> {
  await withPage(browser, { room }, async (page) => {
    await say(page, "Here\nunknown");
    await untilIdle(page, ANSWER);

    return [];
  });

  rmSync(room.folder, { recursive: true });

  return withPage(browser, { room, folder: null }, async (page) => {
    await messageOf(page).pressSequentially("on");
    await page.getByRole("alert").waitFor();

    const said = await page.getByRole("alert").innerText();

    await page.getByRole("button", { name: "Retry", exact: true }).waitFor();
    await page.getByRole("button", { name: "Remove", exact: true }).click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
    await page.locator("main").getByRole("button", { name: "New thread" }).waitFor();

    return same("the card names the folder", said.includes("harness-demo"), true);
  });
}

export async function check(browser: Browser): Promise<string[]> {
  const kept = await inRoom(async (room) => {
    const again = { room, folder: null };

    return [
      ...(await withPage(browser, { room }, three)),
      ...(await withPage(browser, again, asLeft)),
      ...(await withPage(browser, again, removesAll)),
      ...(await withPage(browser, { ...again, look: BESIDE }, nothingOpen)),
    ];
  });

  const gone = await inRoom((room) => folderGone(browser, room));

  return [...kept, ...gone.map((fault) => `a missing folder: ${fault}`)];
}
