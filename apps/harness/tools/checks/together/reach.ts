import {
  type Browser,
  type Locator,
  type Page,
  webkit,
} from "../../../web/node_modules/@playwright/test";
import { settle, tabTo, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { choose, differs, goTo, onRow, SMALLEST } from "../support/together/acting";
import { PLAN, untilResting } from "../support/together/real";
import { say } from "../app";

const POPUPS = '[data-slot="dialog-popup"], [role="alertdialog"]';
const PARTS = '[role="treeitem"], [role="tree"]';

const OPENED = [
  ["Exporter", "Rename…"],
  ["Exporter", "Move under…"],
  ["Exporter", "Settle…"],
  ["Exporter", "Remove…"],
  ["Release", "Notes…"],
  ["Release", "Rename…"],
] as const;

async function build(page: Page): Promise<void> {
  await say(page, `${PLAN}\ntree-build`);
  await page.getByText("Used 3 tools").waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
}

async function outside(part: Locator): Promise<string[]> {
  return part.getByRole("button").evaluateAll((all) =>
    all
      .filter((one) => {
        const { top, bottom, left, right } = one.getBoundingClientRect();

        return top < 0 || left < 0 || bottom > innerHeight || right > innerWidth;
      })
      .map((one) => `${one.textContent} is out of sight`),
  );
}

async function names(page: Page): Promise<string[]> {
  await build(page);
  await untilResting(page);

  const found = await page.locator(PARTS).evaluateAll((all) =>
    all.map((one) => {
      return [one.role, one.ariaLevel, one.ariaExpanded, one.ariaLabel?.split(",")[0]].join(" ");
    }),
  );

  return differs("the tree", found, [
    "tree   Threads",
    "treeitem 1 true Checkout",
    "treeitem 1 true Release",
    `treeitem 2 true ${PLAN}`,
    "treeitem 3 true Exporter",
    "treeitem 4  Columns",
    "treeitem 4  Widths",
    "treeitem 3 true Release notes",
    "treeitem 4  Round the prices",
  ]);
}

async function byTab(page: Page): Promise<string[]> {
  await build(page);
  await page.getByLabel("Search threads").focus();
  await tabTo(page, /^New group$/);
  await tabTo(page, new RegExp(`^${PLAN}`));

  const ring = await page.locator("*:focus").evaluate((row) => getComputedStyle(row).boxShadow);

  await page.keyboard.press("Tab");
  await untilFocused(page, /^Settled, no threads$/);

  return ring === "none" ? ["a row has no ring"] : [];
}

async function opensAndCloses(page: Page, opened: readonly (readonly [string, string])[]) {
  const faults: string[] = [];

  for (const [row, item] of opened) {
    await choose(page, row, item);
    await settle(page);
    faults.push(...(await outside(page.locator(POPUPS))));
    await page.keyboard.press("Escape");
    await page.locator(POPUPS).waitFor({ state: "hidden" });
    await settle(page);
    faults.push(...(await onRow(page, row)).map((fault) => `after ${item} ${fault}`));
  }

  return faults;
}

async function goesBack(page: Page): Promise<string[]> {
  await build(page);
  await untilResting(page);

  return opensAndCloses(page, OPENED);
}

async function small(page: Page): Promise<string[]> {
  await build(page);
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await goTo(page, "Exporter");

  return opensAndCloses(page, OPENED);
}

const CASES: Case[] = [
  { name: "names and levels", play: names },
  { name: "Tab", play: byTab },
  { name: "the way back of the focus", play: goesBack },
  { name: "the smallest window", look: SMALLEST, play: small },
];

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
