import { renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { type Case, playAll } from "../support/cases";
import { framesIn, openLarge, showPage, writePage } from "../support/pages/shown";
import { newThread, same, until } from "../support/threads";

const CHANGED = "Changed since it was shown";
const GONE = "The file is gone. This is the page as it was shown.";
const RELOADED_MS = 1_000;
const DOWN = 900;
const SAVES = 10;
const BETWEEN_SAVES_MS = 30;

function version(at: number): string {
  return `<body style="height: 4000px"><h1>Version ${at}</h1><p>one of ten</p>`;
}

async function shownIn(page: Page): Promise<string> {
  const texts = framesIn(page, "large").last().contentFrame().locator("h1");

  return (await texts.textContent()) ?? "";
}

async function saved(page: Page, app: App, save: (at: number) => void): Promise<string[]> {
  await showPage(page, app, version(0));
  await openLarge(page);

  const box = await framesIn(page, "large").boundingBox();

  await page.mouse.move((box?.x ?? 0) + 200, (box?.y ?? 0) + 200);
  await page.mouse.wheel(0, DOWN);
  await page.waitForTimeout(700);

  for (let at = 1; at <= SAVES; at += 1) {
    save(at);
    await page.waitForTimeout(BETWEEN_SAVES_MS);
  }

  const end = Date.now() + RELOADED_MS;

  while ((await shownIn(page)) !== `Version ${SAVES}` && Date.now() < end) {
    await page.waitForTimeout(20);
  }

  await page.waitForTimeout(300);

  const frames = await framesIn(page, "large").count();
  const last = page.frames().at(-1);
  const place = await last?.evaluate(() => scrollY);
  const inReply = framesIn(page, "conversation").contentFrame().locator("h1");

  return [
    ...same("the version within a second", await shownIn(page), `Version ${SAVES}`),
    ...same("the place on the page", place, DOWN),
    ...same("the frames that are left", frames, 1),
    ...same("the page in the reply", await inReply.textContent(), "Version 0"),
    ...same("the note", await page.getByText(CHANGED).count(), 1),
  ];
}

function writtenOver(page: Page, app: App): Promise<string[]> {
  return saved(page, app, (at) => writePage(app, version(at)));
}

function replaced(page: Page, app: App): Promise<string[]> {
  const { folder } = app.room;

  return saved(page, app, (at) => {
    writeFileSync(join(folder, "next.html"), version(at));
    renameSync(join(folder, "next.html"), join(folder, "no-such-page.html"));
  });
}

async function gone(page: Page, app: App): Promise<string[]> {
  await showPage(page, app, version(0));
  writePage(app, version(1));
  await openLarge(page);
  await page.getByText(CHANGED).waitFor();
  rmSync(join(app.room.folder, "no-such-page.html"));
  await page.getByText(GONE).waitFor();
  await until(async () => (await shownIn(page)) === "Version 0", "the page as it was shown");
  await page.getByRole("button", { name: "Back to conversation" }).click();
  await openLarge(page);
  await page.getByText(GONE).waitFor();

  return same("the page of a file that is gone", await shownIn(page), "Version 0");
}

async function byAnother(page: Page, app: App): Promise<string[]> {
  await showPage(page, app, version(0));
  await newThread(page);
  await showPage(page, app, version(5));
  await openLarge(page);
  await until(async () => (await shownIn(page)) === "Version 5", "the page of the second thread");

  const own = await page.getByText(CHANGED).count();

  await page.keyboard.press("Control+Tab");
  await framesIn(page, "large").waitFor({ state: "detached" });
  await openLarge(page);
  await page.getByText(CHANGED).waitFor();

  return [
    ...same("the note in the thread that wrote the file", own, 0),
    ...same("the page of the first thread", await shownIn(page), "Version 5"),
  ];
}

const CASES: Case[] = [
  { name: "ten saves by writing over", play: writtenOver },
  { name: "ten saves by replacing", play: replaced },
  { name: "a file that is gone", play: gone },
  { name: "a file another thread wrote", play: byAnother },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
