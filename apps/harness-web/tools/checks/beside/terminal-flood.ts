import { existsSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { LAST_WORDS, sizeOf, writeLongFile } from "../support/terminal/bytes";
import { type Case, playAll } from "../support/cases";
import { enter, KEY, openShell, PROMPT, untilClosed, untilShown } from "../support/terminal/shell";
import { messageOf, same, until } from "../support/threads";

const FLOOD = "y\ny\ny\ny";
const SECONDS = 30;
const SETTLED_AFTER = 10;
const HIDDEN_SECONDS = 8;
const MOST_GROWTH_MB = 10;
const LONGEST_LETTER_MS = 50;
const LONGEST_STOP_MS = 1_000;
const HANGS_MS = 9_000;
const LONG_MB = 50;
const LONGEST_FILE_MS = 90_000;
const REPLY = "Run this to try it";

function atMost(what: string, found: number, most: number): string[] {
  return found <= most ? [] : [`${what} is ${found}, more than ${most}`];
}

async function letterTakes(page: Page): Promise<number> {
  await messageOf(page).focus();

  return page.evaluate(async () => {
    const field = document.activeElement as HTMLTextAreaElement;
    const taken: number[] = [];

    for (let at = 0; at < 20; at += 1) {
      const start = performance.now();

      document.execCommand("insertText", false, "x");
      await new Promise(requestAnimationFrame);
      taken.push(performance.now() - start);
      await new Promise((then) => setTimeout(then, 40));
    }

    field.select();
    document.execCommand("delete");

    return Math.round(taken.sort((one, other) => one - other)[10] ?? 0);
  });
}

async function memoryDuring(pid: number, seconds: number): Promise<number[]> {
  const sizes: number[] = [];

  for (let second = 0; second < seconds; second += 1) {
    sizes.push(sizeOf(pid));
    await Bun.sleep(1_000);
  }

  return sizes;
}

function grown(what: string, sizes: number[]): string[] {
  return atMost(
    `${what} (${sizes.join(" ")})`,
    Math.max(...sizes) - Math.min(...sizes),
    MOST_GROWTH_MB,
  );
}

async function stops(page: Page): Promise<number> {
  await page.locator("[data-shell]").click();

  const start = Date.now();

  await page.keyboard.press("Control+c");
  await untilShown(page, PROMPT, 5_000);

  return Date.now() - start;
}

async function answersUnder(page: Page): Promise<string[]> {
  const letter = await letterTakes(page);

  await say(page, "reply real");
  await untilIdle(page, REPLY);

  return atMost("a letter in the message field, in ms", letter, LONGEST_LETTER_MS);
}

async function floods(page: Page, { pid }: App): Promise<string[]> {
  await openShell(page);
  await enter(page, "yes");
  await untilShown(page, FLOOD);

  const [sizes, slow] = await Promise.all([memoryDuring(pid, SECONDS), answersUnder(page)]);
  const stopped = await stops(page);

  await enter(page, "clear; yes");
  await untilShown(page, FLOOD);
  await page.keyboard.press(KEY);
  await untilClosed(page);

  const hidden = await memoryDuring(pid, HIDDEN_SECONDS);

  await page.keyboard.press(KEY);
  await untilShown(page, FLOOD);

  const again = await stops(page);

  return [
    ...slow,
    ...grown("the growth while shown, in MB", sizes.slice(SETTLED_AFTER)),
    ...grown("the growth while hidden, in MB", hidden),
    ...atMost("the way to the prompt, in ms", stopped, LONGEST_STOP_MS),
    ...atMost("the way to the prompt after hiding, in ms", again, LONGEST_STOP_MS),
  ];
}

async function readsOn(page: Page, { room, pid }: App): Promise<string[]> {
  await openShell(page);
  await enter(page, "sleep 1; seq 900000; touch done");

  const start = Date.now();

  const hangs = page.evaluate((longest) => {
    const end = Date.now() + longest;

    while (Date.now() < end) {
      performance.now();
    }
  }, HANGS_MS);

  await until(() => existsSync(join(room.folder, "done")), "the command ends");

  const took = Date.now() - start;
  const size = sizeOf(pid);

  await hangs;
  await untilShown(page, /899999\n900000\n/);

  return [
    ...atMost("the command under a page that hangs, in ms", took, HANGS_MS - 500),
    ...atMost("the memory of the app, in MB", size, 400),
  ];
}

async function showsLongFile(page: Page, { room, pid }: App): Promise<string[]> {
  await writeLongFile(room.folder, LONG_MB);
  await openShell(page);

  const before = sizeOf(pid);

  await enter(page, "cat long.txt");
  await untilShown(page, "with some words");

  const [slow] = await Promise.all([
    answersUnder(page),
    untilShown(page, LAST_WORDS, LONGEST_FILE_MS),
  ]);

  const after = sizeOf(pid);

  return [
    ...slow,
    ...same("the end is followed by the prompt", PROMPT.test(await untilShown(page, PROMPT)), true),
    ...atMost("the memory after it, in MB", after - before, 60 + MOST_GROWTH_MB),
  ];
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    { name: "yes for 30 seconds", play: floods },
    { name: "a page that hangs", play: readsOn },
    { name: "a file of 50 MB during a reply", play: showsLongFile },
  ];

  return playAll(browser, cases, 1);
}
