import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { type Case, playAll } from "../support/cases";
import { same, threadRow } from "../support/threads";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

const LATER: [number, string][] = [
  [MINUTE, "1m"],
  [4 * MINUTE, "5m"],
  [20 * HOUR + 56 * MINUTE, "21h"],
  [3 * DAY + 4 * HOUR, "4d"],
];

async function grow(page: Page): Promise<string[]> {
  await page.clock.install();
  await page.reload();
  await say(page, "Old\nunknown");
  await untilIdle(page, "I am a fake agent");

  const row = threadRow(page, "Old");

  await row.getByText("now", { exact: true }).waitFor();

  const shown: string[] = [];

  for (const [passed, age] of LATER) {
    await page.clock.fastForward(passed);
    await row.getByText(age, { exact: true }).waitFor();
    shown.push(await row.innerText());
  }

  return same(
    "the row as time goes by",
    shown.map((text) => text.replaceAll(/\s+/g, " ").trim()),
    LATER.map(([, age]) => `Old ${age}`),
  );
}

const CASES: Case[] = [{ name: "the age of a row", play: grow }];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
