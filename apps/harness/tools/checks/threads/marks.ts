import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { allow, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { newThread, openThread, rowNames, same, threadRow } from "../support/threads";

const STARTED: Record<string, string> = {
  "At work": "steps slow",
  "Also at work": "steps slow",
  Allowed: "permissions",
  Asked: "question",
  Broken: "error",
  Done: "think real",
};

const WORDS: Record<string, string> = {
  "At work": "Working",
  "Also at work": "Working",
  Allowed: "Permission",
  Asked: "Question",
  Broken: "Failed",
  Done: "Finished",
};

async function startAll(page: Page): Promise<void> {
  for (const [title, message] of Object.entries(STARTED)) {
    await newThread(page);
    await say(page, `${title}\n${message}`);
  }

  await newThread(page);

  for (const [title, word] of Object.entries(WORDS)) {
    await threadRow(page, `${title}, Fake agent, ${word}`).waitFor();
  }
}

async function eachMark(page: Page): Promise<string[]> {
  await startAll(page);
  await openThread(page, "Done");
  await settle(page);

  const seen = await rowNames(page);

  await openThread(page, "Allowed");
  await allow(page);
  await page.getByText("Request 1 of 2").waitFor({ state: "hidden" });
  await allow(page);
  await threadRow(page, "Allowed, Fake agent, Permission").waitFor({ state: "detached" });
  await openThread(page, "At work");
  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await page.getByText("Stopped", { exact: true }).waitFor();
  await settle(page);

  const names = await rowNames(page);

  return [
    ...same("the opened thread", seen.includes("Done, Fake agent"), true),
    ...same("the stopped thread", names.includes("At work, Fake agent"), true),
    ...same("the other at work", names.includes("Also at work, Fake agent, Working"), true),
  ];
}

async function closedGroup(page: Page): Promise<string[]> {
  await startAll(page);

  const header = page.locator('[data-row^="f:"]');

  await header.click();
  await settle(page);

  const closed = await rowNames(page);

  await page.reload();
  await header.waitFor();

  const kept = await rowNames(page);

  await header.click();
  await settle(page);

  return [
    ...same("the closed group", closed, ["harness-demo, 7, Permission"]),
    ...same("the group after a reload", kept, closed),
    ...same("the rows of the opened group", (await rowNames(page)).length, 8),
  ];
}

const CASES: Case[] = [
  { name: "each mark", play: eachMark },
  { name: "a closed group", play: closedGroup },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
