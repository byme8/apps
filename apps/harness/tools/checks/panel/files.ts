import { readFileSync } from "node:fs";

import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { copied, rowOf, settle, untilFocused } from "../support/acting";
import { cardOf, is, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import {
  button,
  contentOf,
  count,
  fileOf,
  LINE_300,
  LIST,
  nameOf,
  NOTES,
  openList,
  pathIn,
  readFiles,
  scrolled,
  scrollTo,
} from "../support/panel";
import { followed } from "../support/panel/following";
import { afterRestart, perThread } from "../support/panel/threads";
import { messageOf } from "../support/threads";

function entryOf(row: Locator): Locator {
  return row.locator("xpath=ancestor::*[@data-entry]");
}

async function fromBodies(page: Page, app: App, row: Locator): Promise<string[]> {
  await entryOf(row)
    .getByRole("link", { name: fileOf(app, LIST), exact: true })
    .click();

  const faults = await is("a path in the body", () => nameOf(page), fileOf(app, LIST));

  await button(page, "Back").click();

  const changed = rowOf(page, `Edit ${LIST}`);

  await changed.click({ position: { x: 14, y: 12 } });

  await entryOf(changed)
    .getByRole("link", { name: fileOf(app, LIST), exact: true })
    .click();

  return [...faults, ...(await is("a path above a change", () => nameOf(page), fileOf(app, LIST)))];
}

async function opened(page: Page, app: App): Promise<string[]> {
  await readFiles(page);

  const row = rowOf(page, `Read ${LIST}`);
  const unfolded = () => row.getAttribute("aria-expanded");
  const colours = () => contentOf(page).locator("code span[style]").count();

  await openList(page);

  const faults = [
    ...(await is("the path", () => nameOf(page), fileOf(app, LIST))),
    ...(await is("a press on the path unfolds nothing", unfolded, "false")),
    ...(await is("coloured", async () => (await colours()) > 100, true)),
    ...(await is(
      "the numbers",
      () => contentOf(page).locator(".numbered").first().getAttribute("data-numbers"),
      Array.from({ length: 200 }, (_, at) => at + 1).join("\n"),
    )),
  ];

  await row.click({ position: { x: 14, y: 12 } });
  faults.push(...(await is("a press beside the path unfolds", unfolded, "true")));

  await pathIn(page, "Search for resize", NOTES).click();
  faults.push(...(await is("a path after the title", () => nameOf(page), fileOf(app, NOTES))));

  return [...faults, ...(await fromBodies(page, app, row))];
}

function contextOf(page: Page): Locator {
  return page.getByRole("complementary", { name: "Compacted context" });
}

async function toContext(page: Page, app: App): Promise<string[]> {
  await say(page, "compacting");
  await untilIdle(page, "I go on with the summary");
  await readFiles(page);
  await openList(page);
  await scrollTo(page, LINE_300);
  await pathIn(page, `Read ${NOTES}`, NOTES).click();
  await is("the notes", () => nameOf(page), fileOf(app, NOTES));

  const line = page.locator('[data-divider="compaction"]').getByRole("button");

  await line.click();

  const context = contextOf(page);
  const faults = await is("the context", () => context.count(), 1);

  await line.click();
  await settle(page);

  return [...faults, ...(await is("the line never closes", () => context.count(), 1))];
}

async function walked(page: Page, app: App): Promise<string[]> {
  const faults = await toContext(page, app);
  const context = contextOf(page);

  await contentOf(page).evaluate((view) => view.scrollTo(0, 90));

  const place = await scrolled(page);

  await settle(page);
  await button(page, "Back").click();
  faults.push(...(await is("back once", () => nameOf(page), fileOf(app, NOTES))));
  await button(page, "Back").click();

  faults.push(
    ...(await is("back twice", () => nameOf(page), fileOf(app, LIST))),
    ...(await is("the place in the file", () => scrolled(page), LINE_300)),
    ...(await is("nothing before it", () => button(page, "Back").isDisabled(), true)),
  );

  await button(page, "Forward").click();
  await is("forward", () => nameOf(page), fileOf(app, NOTES));
  await button(page, "Forward").click();

  faults.push(
    ...(await is("forward twice", () => context.count(), 1)),
    ...(await is("the place in the context", () => scrolled(page), place)),
    ...(await is("nothing after it", () => button(page, "Forward").isDisabled(), true)),
  );

  await button(page, "Back").click();
  await button(page, "Back").click();
  await is("at the first", () => nameOf(page), fileOf(app, LIST));
  await pathIn(page, "Search for resize", NOTES).click();

  return [
    ...faults,
    ...(await is("opened from the middle", () => nameOf(page), fileOf(app, NOTES))),
    ...(await is("what came after is cut", () => button(page, "Forward").isDisabled(), true)),
  ];
}

async function focused(page: Page): Promise<string[]> {
  await readFiles(page);
  await messageOf(page).focus();

  const faults = await is("the card at first", () => cardOf(page).count(), 1);

  await openList(page);
  await untilFocused(page, "Content of File list.rs");
  faults.push(...(await is("no card beside the panel", () => cardOf(page).count(), 0)));
  await pathIn(page, `Read ${NOTES}`, NOTES).click();
  await untilFocused(page, "Content of File list.md");
  await button(page, "Back").focus();
  await page.keyboard.press("Enter");
  await untilFocused(page, "Content of File list.rs");
  await page.keyboard.press("Escape");
  faults.push(...(await is("Escape closes", count(page), 0)));
  await untilFocused(page, "Message");
  faults.push(...(await is("the card is back", () => cardOf(page).count(), 1)));
  await pathIn(page, `Read ${LIST}`, LIST).focus();
  await page.keyboard.press("Enter");
  await untilFocused(page, "Content of File list.rs");
  await page.keyboard.press("Escape");
  await untilFocused(page, LIST);

  return faults;
}

async function copies(page: Page, app: App): Promise<string[]> {
  await readFiles(page);
  await openList(page);
  await contentOf(page).locator("code").first().click();
  await page.keyboard.press("ControlOrMeta+a");

  const whole = await copied(page);
  const wanted = readFileSync(fileOf(app, LIST), "utf8");

  if (whole.trimEnd() === wanted.trimEnd()) {
    return [];
  }

  const at = [...wanted].findIndex((letter, place) => letter !== whole[place]);

  return [`the copy differs at ${at}: ${JSON.stringify(whole.slice(at - 20, at + 40))}`];
}

const CASES: Case[] = [
  { name: "opened", look: WIDE, play: opened },
  { name: "followed", look: WIDE, play: followed },
  { name: "walked", look: WIDE, play: walked },
  { name: "per thread", look: WIDE, play: perThread },
  { name: "focus", look: WIDE, play: focused },
  { name: "copied", look: WIDE, play: copies },
];

export async function check(browser: Browser): Promise<string[]> {
  return [...(await playAll(browser, CASES)), ...(await afterRestart(browser))];
}
