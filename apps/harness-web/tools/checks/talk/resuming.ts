import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle, topOf } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { messageOf, same } from "../support/threads";

type Kind = "fold" | "run";

const RUN = /^Read 1 file, changed/;
const REPLIES = "[data-entry]";
const NEAR = 2;
const FEW = 12;
const FAR_UP = 4_000;
const LATE_MEASURE = "ResizeObserver loop completed with undelivered notifications";
const LATER_MS = 1_500;

function last(page: Page): Promise<number> {
  return page.locator(REPLIES).evaluateAll((rows) => {
    return Math.max(...rows.map((row) => Number((row as HTMLElement).dataset.entry)));
  });
}

function fromEnd(page: Page): Promise<number> {
  return page.evaluate(() => {
    const inside = [...document.querySelectorAll('[data-testid="conversation"] *')];
    const view = inside.find((one) => one.scrollHeight > one.clientHeight + 100);

    return view ? view.scrollHeight - view.clientHeight - view.scrollTop : 0;
  });
}

async function begin(page: Page, kind: Kind): Promise<void> {
  await say(page, "tools fast");
  await page.getByText("Those were all of them.").waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });

  if (kind === "fold") {
    await page.getByRole("button", { name: RUN }).click();
    await say(page, "think fast");
    await page.getByText("I clear both in the same place").waitFor();
  }

  await say(page, "long real");
  await settle(page);
}

async function isLeftBehind(page: Page, kind: Kind): Promise<string[]> {
  await begin(page, kind);

  const name = kind === "run" ? RUN : "Read src/list/scroll.rs";
  const row = page.getByRole("button", { name }).first();

  await page.mouse.move(650, 200);
  await page.mouse.wheel(0, -FAR_UP);
  await settle(page);
  await row.click();

  const before = await topOf(row);
  const count = await last(page);

  while ((await last(page)) < count + 1) {
    await page.waitForTimeout(100);
  }

  await page.waitForTimeout(LATER_MS);

  const moved = Math.abs((await topOf(row)) - before);
  const behind = await fromEnd(page);

  await messageOf(page).fill("further");
  await page.keyboard.press("Enter");
  await settle(page);

  return [
    ...(moved > NEAR ? [`the opened row moved by ${Math.round(moved)} px`] : []),
    ...same("the end was left", behind > FEW, true),
    ...same("the end is in view after sending", (await fromEnd(page)) <= FEW, true),
  ];
}

const CASES: Case[] = [
  { name: "a run is opened", play: (page) => isLeftBehind(page, "run") },
  { name: "a row is opened", play: (page) => isLeftBehind(page, "fold") },
];

export async function check(browser: Browser): Promise<string[]> {
  const faults = await playAll(browser, CASES);

  return faults.filter((fault) => !fault.includes(LATE_MEASURE));
}
