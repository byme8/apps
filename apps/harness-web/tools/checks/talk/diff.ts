import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import {
  clipboardOf,
  copied,
  focusedIn,
  lacking,
  replyOf,
  rowOf,
  settle,
  tabTo,
} from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { until } from "../support/threads";

const TITLE = "Edit src/change.rs";
const LINE = "added_line(3);";
const LATER = "added_line(6);";
const LINE_HEIGHT = 30;

function lineOf(page: Page, words: string): Locator {
  return page.locator("[data-entry] [data-line]").filter({ hasText: words }).first();
}

async function opened(page: Page): Promise<void> {
  await say(page, "change");
  await untilIdle(page, "The file is changed.");
  await rowOf(page, TITLE).click();
  await lineOf(page, LINE).waitFor();
  await settle(page);
}

function same(what: string, found: string, wanted: string): string[] {
  const isSame = found.trim() === wanted;

  return isSame ? [] : [`${what} takes ${JSON.stringify(found.slice(0, 80))}, not "${wanted}"`];
}

async function selects(page: Page): Promise<string[]> {
  await opened(page);

  const line = lineOf(page, LINE);
  const word = { position: { x: 60, y: 8 } };

  await line.dblclick(word);

  const double = same("a double click", await copied(page), "added_line");

  await line.click({ clickCount: 3, ...word });

  const triple = same("a triple click", await copied(page), LINE);

  return [...double, ...triple];
}

async function selectsFurther(page: Page): Promise<string[]> {
  await opened(page);
  await lineOf(page, LINE).click({ position: { x: 34, y: 8 } });
  await lineOf(page, LATER).click({ modifiers: ["Shift"], position: { x: 160, y: 8 } });

  return lacking(await copied(page), [LINE, "added_line(4);", "added_line(5);", "added_line(6"]);
}

async function takesAll(page: Page): Promise<string[]> {
  await opened(page);
  await lineOf(page, LINE).click({ position: { x: 60, y: 8 } });
  await page.keyboard.press("ControlOrMeta+a");

  const all = await copied(page);

  const ends = lacking(all, [
    "fn change() {",
    "keep_line(1);",
    LINE,
    "the_end);",
    "keep_line(400);",
  ]);

  const old = all.includes("keep_line(341);") ? ["Cmd+A takes both sides"] : [];

  await page.keyboard.press("Escape");
  await replyOf(page, "The file is changed.").click({ clickCount: 3 });

  const other = same("a reply", await copied(page), "The file is changed.");

  await lineOf(page, LINE).click({ position: { x: 60, y: 8 } });
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("Escape");
  await page.keyboard.press("ControlOrMeta+c");
  await settle(page);

  const after = same("Cmd+C after Escape", await clipboardOf(page), "The file is changed.");

  return [...ends, ...old, ...other, ...after];
}

async function unfoldsByKey(page: Page): Promise<string[]> {
  await opened(page);

  const folds = page.locator("[data-entry] [data-expand-button]").filter({ visible: true });
  const folded = await folds.count();

  await page.getByRole("button", { name: TITLE }).last().focus();
  await tabTo(page, /^Show \d+ unchanged lines?$/);
  await page.keyboard.press("Enter");
  await until(async () => (await folds.count()) === folded - 1, "one fold less");
  await settle(page);

  const next = await focusedIn(page);

  await page.keyboard.press("Space");
  await until(async () => (await folds.count()) < folded - 1, "two folds less");

  return next.startsWith("Show ") ? [] : [`the focus is on "${next}" and not on the next fold`];
}

async function scrollsSideways(page: Page): Promise<string[]> {
  await opened(page);
  await lineOf(page, LINE).hover();

  const long = lineOf(page, "long_line(");

  for (let step = 0; step < 40 && !(await long.isVisible()); step += 1) {
    await page.mouse.wheel(0, 120);
    await page.waitForTimeout(40);
  }

  await long.waitFor();
  await long.hover({ position: { x: 60, y: 8 } });

  const left = (): Promise<number> => long.evaluate((line) => line.getBoundingClientRect().left);
  const { height } = (await long.boundingBox()) ?? { height: 0 };
  const before = await left();

  await page.mouse.wheel(400, 0);
  await settle(page);

  return [
    ...(height > LINE_HEIGHT ? [`the long line is ${height} px high: it wraps`] : []),
    ...((await left()) < before - 100 ? [] : ["the long line does not scroll sideways"]),
  ];
}

async function unfolds(page: Page): Promise<string[]> {
  await opened(page);

  const hidden = lineOf(page, "keep_line(50);");
  const wasShown = (await hidden.count()) > 0;

  const { x, y, width, height } = await page
    .locator("[data-entry] [data-expand-button]")
    .first()
    .evaluate((button) => button.getBoundingClientRect());

  await page.mouse.click(x + width / 2, y + height / 2);
  await hidden.waitFor({ state: "attached" });

  return wasShown ? ["the lines between two changes were never hidden"] : [];
}

const CASES: Case[] = [
  { name: "double and triple click", play: selects },
  { name: "Shift+click", play: selectsFurther },
  { name: "Cmd+A, Cmd+C and Escape", play: takesAll },
  { name: "a long line", play: scrollsSideways },
  { name: "hidden lines", play: unfolds },
  { name: "hidden lines by keyboard", play: unfoldsByKey },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 1);
}
