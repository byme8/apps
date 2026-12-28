import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle, untilFocused } from "../support/acting";
import { choose, differs, drag, goTo, onRow, rowNamed } from "../support/together/acting";
import {
  buildTree,
  dialogOf,
  HELP,
  overRestart,
  PLAN,
  tellAll,
  TREE,
  untilRows,
} from "../support/together/real";
import { inRoom, openThread, untilOpen, withPage } from "../support/threads";

const OF_TREE = TREE.replace("1 Checkout | ", "");
const LOGIN = "Fix the login page";
const ITEMS = ["New thread", "Rename…", "Notes…", "Move up", "Move down", "Delete"];

async function named(page: Page, name: string): Promise<string | null> {
  const field = dialogOf(page).getByRole("textbox", { name: "Name" });

  await field.fill(name);
  await page.keyboard.press("Enter");
  await settle(page);

  if ((await dialogOf(page).count()) === 0) {
    return null;
  }

  return dialogOf(page).getByRole("alert").innerText();
}

async function makes(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await page.getByRole("button", { name: "New group", exact: true }).click();
  await untilFocused(page, "Name");

  const refused = [await named(page, "  "), await named(page, "release")];
  const made = await named(page, "Later");

  faults.push(...(await onRow(page, "Later")));
  faults.push(...(await untilRows(page, `${TREE} | 1 Later`, "a new group")));

  const empty = await page.getByText("No threads", { exact: true }).count();

  await goTo(page, "Later");
  await page.keyboard.press("F2");

  const taken = await named(page, "Checkout");

  await named(page, "Next week");
  await choose(page, "Next week", "Move up");
  faults.push(...(await untilRows(page, `1 Checkout | 1 Next week | ${OF_TREE}`, "moved up")));
  await drag(page, "Next week", "Checkout");

  return [
    ...faults,
    ...differs("the refusals", refused, [
      "Enter a name.",
      "There is already a group called release.",
    ]),
    ...differs("a name that is free", made, null),
    ...differs("a taken name", taken, "There is already a group called Checkout."),
    ...differs("empty groups", empty, 2),
    ...(await untilRows(page, `1 Next week | ${TREE}`, "the header dragged up")),
  ];
}

async function kept(page: Page): Promise<string[]> {
  const faults = await untilRows(page, `1 Next week | ${TREE}`);

  await goTo(page, "Release");
  await page.keyboard.press("Shift+F10");

  const items = await page.getByRole("menuitem").allInnerTexts();

  await page.keyboard.press("Escape");
  await settle(page);
  await choose(page, "Release", "Delete");

  const left = `1 Next week | 1 Checkout | ${OF_TREE.replace("1 Release", "1 harness-demo")}`;

  return [
    ...faults,
    ...differs("the menu", items, ITEMS),
    ...differs("asked", await dialogOf(page).count(), 0),
    ...(await untilRows(page, left, "without the group")),
  ];
}

async function drafts(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await openThread(page, PLAN);
  await rowNamed(page, "Checkout").hover();
  await page.getByRole("button", { name: "New thread in Checkout" }).click();
  await page.getByText("In “Checkout”").waitFor();
  await untilOpen(page, "New thread");
  faults.push(...(await onRow(page, "Message")));
  await say(page, `${LOGIN}\nunknown`);
  await page.getByText(HELP).last().waitFor();

  const shown = TREE.replace("1 Checkout", `1 Checkout | 2 ${LOGIN}`);

  return [...faults, ...(await untilRows(page, shown, "the thread of the draft"))];
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return tellAll(browser, [
    { name: "a group", play: (used) => overRestart(used, { before: makes, after: kept }) },
    { name: "its plus", play: (used) => inRoom((room) => withPage(used, { room }, drafts)) },
  ]);
}
