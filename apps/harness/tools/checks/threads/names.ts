import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { focusedIn, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { newThread, same, threadRow } from "../support/threads";

const TREE = [
  '- complementary "Threads":',
  '- tree "Threads":',
  '- treeitem "harness-demo, 2" [expanded] [level=1]:',
  '- treeitem "New thread, Fake agent, Draft" [level=2] [selected]:',
  '- treeitem "Done, Fake agent" [level=2]',
  '- separator "Width of the sidebar"',
  '- img "Folder: harness-demo"',
  '- heading "New thread" [level=1]:',
  '- heading "What should we build in Folder: harness-demo ?" [level=2]',
];

const REACHED = [
  "Filter by folder",
  "New thread",
  "New thread, Fake agent, Draft",
  "Actions for “New thread”",
  "Message",
];

const EDGED = ["Message", "Search threads"];
const MOST_TABS = 22;
const FADE_MS = 250;

async function tree(page: Page): Promise<string[]> {
  await say(page, "Done\nunknown");
  await untilIdle(page, "I am a fake agent");
  await settle(page);
  await newThread(page);
  await settle(page);

  const shown = (await page.locator("body").ariaSnapshot()).replaceAll("'", "");

  return TREE.filter((line) => !shown.includes(line)).map((line) => `the tree lacks ${line}`);
}

function lookOf(element: Element): string {
  const { outlineStyle, outlineColor, boxShadow } = getComputedStyle(element);

  return [outlineStyle, outlineColor, boxShadow].join(" ");
}

async function hasRing(page: Page): Promise<boolean> {
  const focused = await page.evaluateHandle(() => document.activeElement ?? document.body);

  await page.waitForTimeout(FADE_MS);

  const withFocus = await focused.evaluate(lookOf);

  await focused.evaluate((element) => (element as HTMLElement).blur());
  await page.waitForTimeout(FADE_MS);

  const without = await focused.evaluate(lookOf);

  await focused.evaluate((element) => (element as HTMLElement).focus());

  return withFocus !== without;
}

async function reached(page: Page): Promise<string[]> {
  await say(page, "Done\nunknown");
  await untilIdle(page, "I am a fake agent");
  await newThread(page);
  await settle(page);
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());

  const names: string[] = [];
  const faults: string[] = [];

  for (let pressed = 0; pressed < MOST_TABS; pressed += 1) {
    await page.keyboard.press("Tab");

    const name = await focusedIn(page);
    const isNew = name !== "" && !names.includes(name) && !EDGED.includes(name);

    if (isNew && !(await hasRing(page))) {
      faults.push(`"${name}" shows no ring`);
    }

    names.push(name);
  }

  const missed = REACHED.filter((name) => !names.includes(name));
  const others = names.filter((name) => name.startsWith("Done,"));

  return [
    ...missed.map((name) => `Tab does not reach "${name}"`),
    ...same("stops on other rows", others.length, 0),
    ...faults,
  ];
}

async function byMouseWithoutRing(page: Page): Promise<string[]> {
  await say(page, "Done\nunknown");
  await untilIdle(page, "I am a fake agent");
  await newThread(page);
  await threadRow(page, "Done").click();
  await settle(page);

  const hasRing = await threadRow(page, "Done").evaluate((row) => row.matches(":focus-visible"));

  return same("a ring after a click", hasRing, false);
}

const CASES: Case[] = [
  { name: "the tree of names", play: tree },
  { name: "Tab through the window", play: reached },
  { name: "a click", play: byMouseWithoutRing },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
