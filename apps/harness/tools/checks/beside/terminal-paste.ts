import { existsSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { SMALLEST } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { enter, openShell, untilShown } from "../support/terminal/shell";
import { same } from "../support/threads";

const LATER_MS = 1_000;
const HOSTILE = "echo safe\u001b[201~\ntouch pwned\n";

async function paste(page: Page, text: string): Promise<void> {
  await page.locator("[data-shell] textarea").evaluate((field, pasted) => {
    const clipboardData = new DataTransfer();

    clipboardData.setData("text/plain", pasted);
    field.dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true }));
  }, text);
}

async function runsNothing(page: Page, { room }: App): Promise<string[]> {
  await openShell(page);
  await paste(page, HOSTILE);
  await untilShown(page, "touch pwned");
  await page.waitForTimeout(LATER_MS);

  return same("pasted lines ran", existsSync(join(room.folder, "pwned")), false);
}

async function pastesText(page: Page): Promise<string[]> {
  await openShell(page);
  await paste(page, "echo pasted-$((40 + 2))");
  await untilShown(page, "echo pasted-");
  await enter(page, "");
  await untilShown(page, "pasted-42");

  return [];
}

async function openedOverThreads(page: Page): Promise<string[]> {
  await page.locator("header").getByRole("button", { name: "Threads" }).click();
  await page.getByTestId("threads-over").waitFor();
  await openShell(page);

  return same("threads over the shell", await page.getByTestId("threads-over").count(), 0);
}

const CASES: Case[] = [
  { name: "opened by key under the threads", look: SMALLEST, play: openedOverThreads },
  { name: "a text that ends the paste itself", play: runsNothing },
  { name: "an ordinary text", play: pastesText },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
