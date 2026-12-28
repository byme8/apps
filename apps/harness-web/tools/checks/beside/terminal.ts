import { mkdirSync, renameSync } from "node:fs";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import {
  buttonOf,
  enter,
  firstLine,
  KEY,
  openShell,
  PROMPT,
  screenOf,
  untilClosed,
  untilInShell,
  untilShown,
} from "../support/terminal/shell";
import { answeredThreads, openThread, same, threadRow } from "../support/threads";

const LAST = /\n12000\n/;
const SCROLLBACK = 10_000;
const LINES = 12_000;
const OLDEST = LINES - SCROLLBACK;
const FULL_SCREEN = "vim -u NONE -c 'set nu ruler' /etc/services";
const SERVICES = "Network services";
const FAILED = "Could not start the terminal: the folder";

function isPressed(page: Page): Promise<string | null> {
  return buttonOf(page).getAttribute("aria-pressed");
}

async function opensAndHides(page: Page, { room }: App): Promise<string[]> {
  const before = await isPressed(page);

  await openShell(page, () => buttonOf(page).click());

  const during = await isPressed(page);

  await enter(page, "clear; pwd; echo $TERM $COLORTERM; tty");

  const said = await untilShown(page, /\n\/dev\/ttys\d+/);

  await enter(page, "clear; n=1; while sleep 0.2; do n=$((n+1)); echo at-$n; done");
  await untilShown(page, "at-2");
  await page.keyboard.press(KEY);
  await untilClosed(page);
  await untilFocused(page, "Message");
  await page.waitForTimeout(1_200);
  await page.keyboard.press(KEY);
  await untilInShell(page);

  const later = await untilShown(page, /at-[78]/, 1_000);

  await page.keyboard.press("Control+c");
  await untilShown(page, PROMPT);
  await untilFocused(page, "Terminal");
  await page.getByRole("textbox", { name: "Message", exact: true }).focus();
  await page.keyboard.press(KEY);
  await untilInShell(page);
  await buttonOf(page).click();
  await untilClosed(page);
  await untilFocused(page, "Message");

  return [
    ...same("the button before and during", [before, during], ["false", "true"]),
    ...same("the folder", said.replaceAll("\n", "").includes(room.folder), true),
    ...same("the kind of terminal", said.includes("xterm-256color truecolor"), true),
    ...same("it ran on while hidden", later.includes("at-"), true),
  ];
}

async function endsWithShell(page: Page): Promise<string[]> {
  await openShell(page);
  await enter(page, "echo the-first; exit");
  await untilClosed(page);
  await untilFocused(page, "Message");
  await openShell(page);

  const shown = await screenOf(page);

  await buttonOf(page).focus();
  await enter(page, "");
  await untilClosed(page);

  return same("a new shell shows the old one", shown.includes("the-first"), false);
}

async function countsIn(page: Page): Promise<string> {
  await openShell(page);
  await enter(page, "seq 12000");
  await untilShown(page, LAST, 20_000);

  return firstLine(page);
}

async function keepsLines(page: Page): Promise<string[]> {
  await answeredThreads(page, ["One", "Two"]);

  const before = await countsIn(page);

  await page.reload();
  await untilShown(page, LAST);

  const reloaded = await firstLine(page);

  await openThread(page, "One");
  await untilClosed(page);
  await openShell(page);
  await enter(page, "echo in-the-other");
  await untilShown(page, /\nin-the-other/);
  await openThread(page, "Two");
  await untilShown(page, LAST);

  const back = await firstLine(page);

  await openThread(page, "One");

  const other = await untilShown(page, /\nin-the-other/);

  return [
    ...same("lines kept", Math.abs(Number(before) - OLDEST) < 60, true),
    ...same("the first line after a reload", reloaded, before),
    ...same("the first line after a switch", back, before),
    ...same("the other thread has lines of this one", other.includes("12000"), false),
  ];
}

async function keepsProgram(page: Page): Promise<string[]> {
  await openShell(page);
  await enter(page, `echo below-it; ${FULL_SCREEN}`);
  await untilShown(page, SERVICES);
  await page.reload();
  await untilShown(page, SERVICES);
  await page.locator("[data-shell]").click();
  await page.locator("[data-shell]").hover();

  for (let turn = 0; turn < 25; turn += 1) {
    await page.mouse.wheel(0, 60);
  }

  await untilShown(page, /\n\s*2\d /);
  await page.keyboard.type("60G");
  await untilShown(page, /60,1/);
  await enter(page, ":q");

  return same("the lines below it", (await untilShown(page, PROMPT)).includes("below-it"), true);
}

async function hasNoFolder(page: Page, { room }: App): Promise<string[]> {
  const note = page.getByText(FAILED);

  renameSync(room.folder, `${room.folder}-away`);
  await page.keyboard.press(KEY);
  await note.waitFor();

  const said = await note.innerText();

  await page.getByRole("button", { name: "Hide" }).click();
  await note.waitFor({ state: "hidden" });
  await untilFocused(page, "Message");
  mkdirSync(room.folder);
  await openShell(page);

  return same("the note", said, `${FAILED} ${room.folder} is missing`);
}

async function keepsDraft(page: Page): Promise<string[]> {
  await openShell(page);
  await enter(page, "echo a-draft");
  await answeredInNew(page);

  const drafts = await threadRow(page, "New thread").count();

  await openThread(page, "New thread");
  await untilShown(page, /\na-draft/);
  await page.locator("[data-shell]").click();
  await enter(page, "exit");
  await untilClosed(page);
  await openThread(page, "One");
  await threadRow(page, "New thread").waitFor({ state: "detached" });

  return same("drafts with a shell", drafts, 1);
}

async function answeredInNew(page: Page): Promise<void> {
  await page
    .getByRole("complementary", { name: "Threads" })
    .getByRole("button", { name: "New thread", exact: true })
    .click();

  await untilClosed(page);
  await answeredThreads(page, ["One"]);
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    { name: "opened and hidden", play: opensAndHides },
    { name: "the end of the shell", play: endsWithShell },
    { name: "the lines of each thread", play: keepsLines },
    { name: "a full-screen program", play: keepsProgram },
    { name: "a missing folder", play: hasNoFolder },
    { name: "a draft with a shell", play: keepsDraft },
  ];

  return playAll(browser, cases);
}
