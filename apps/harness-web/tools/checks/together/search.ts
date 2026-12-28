import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { differs, goTo, SMALLEST } from "../support/together/acting";
import {
  buildTree,
  SETTLE,
  showSettled,
  TREE,
  untilHeld,
  untilResting,
  untilRows,
  useInTurn,
} from "../support/together/real";
import { say } from "../app";

const CLOSED = "1 Checkout | 1 Release";
const FOUND = "1 Release | 2 Plan the release | 2 Exporter | 2 Round the prices";
const NAME = "Search threads";

async function searches(page: Page): Promise<string[]> {
  const faults = await buildTree(page);
  const field = page.getByLabel(NAME);

  await page.getByRole("treeitem", { name: /^Release, / }).click();
  faults.push(...(await untilRows(page, CLOSED, "the closed group")));
  await field.click();
  await page.keyboard.type("RELE p");
  faults.push(...(await untilRows(page, FOUND, "each word")));

  const first = await field.getAttribute("aria-activedescendant");

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Actions for “Exporter”" }).waitFor();
  await untilFocused(page, "Message");
  faults.push(...(await untilRows(page, CLOSED, "the group is still closed")));
  await field.click();
  await page.keyboard.type("nowhere");
  await page.getByText("No threads found").waitFor();
  await page.keyboard.press("Escape");
  await settle(page);

  const left = await field.inputValue();

  await page.keyboard.press("Escape");
  await untilFocused(page, "Message");

  return [...faults, ...differs("the first", first, "t:1"), ...differs("the text", left, "")];
}

async function ofSettled(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await useInTurn(page, ["Widths", "Columns"]);

  for (const [at, title] of ["Columns", "Widths"].entries()) {
    await goTo(page, title);
    await page.keyboard.press(SETTLE);
    await untilHeld(page, at + 1);
  }

  await page.getByLabel(NAME).fill("col");
  await page.getByText("No threads found").waitFor();
  await page.getByLabel(NAME).fill("");
  await showSettled(page);
  await page.getByLabel(NAME).fill("col");
  faults.push(...(await untilRows(page, "1 Columns", "the settled")));
  await page.getByLabel(NAME).press("Escape");
  faults.push(...(await untilRows(page, "1 Columns | 1 Widths", "all of them")));
  await page.getByLabel(NAME).press("Escape");

  return [...faults, ...(await untilRows(page, TREE.replace(" | 4 Columns | 4 Widths", "")))];
}

async function small(page: Page): Promise<string[]> {
  await say(page, "Plan the release\ntree-build");
  await page.getByText("Used 3 tools").waitFor();
  await untilResting(page);
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await goTo(page, "Columns");
  await page.keyboard.press(SETTLE);
  await showSettled(page);

  const faults = await untilRows(page, "1 Columns", "the settled over the conversation");

  await page.getByRole("treeitem").focus();
  await page.keyboard.press("Enter");
  await page.getByRole("tree").waitFor({ state: "detached" });
  await page.getByRole("button", { name: "Actions for “Columns”" }).waitFor();

  return faults;
}

const CASES: Case[] = [
  { name: "a search", play: searches },
  { name: "a search of the settled", play: ofSettled },
  { name: "the smallest window", look: SMALLEST, play: small },
];

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
