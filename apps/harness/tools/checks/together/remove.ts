import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { differs, goTo, rowNamed, SMALLEST } from "../support/together/acting";
import { buildTree, dialogOf, PLAN, press, TREE, untilRows } from "../support/together/real";
import { messageOf, openThread, threadRow } from "../support/threads";

const LOST = "What is removed is erased for good.";

async function ask(page: Page, title: string): Promise<string> {
  await goTo(page, title);
  await page.keyboard.press("Delete");
  await dialogOf(page).waitFor();

  return dialogOf(page).innerText();
}

async function onlyThis(page: Page): Promise<string[]> {
  const faults = await buildTree(page);
  const said = await ask(page, "Exporter");

  await untilFocused(page, "Cancel");
  await page.keyboard.press("Escape");
  await dialogOf(page).waitFor({ state: "hidden" });
  faults.push(...(await untilRows(page, TREE, "after Cancel")));
  await ask(page, "Exporter");
  await press(page, "Remove only this one");

  const left = TREE.replace("3 Exporter | 4 Columns | 4 Widths", "3 Columns | 3 Widths");

  return [
    ...faults,
    ...differs("the words", said.includes("2 threads are below it."), true),
    ...differs("it is for good", said.includes(LOST), true),
    ...(await untilRows(page, left, "the ones below take its place")),
  ];
}

async function all(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await openThread(page, "Columns");
  await say(page, "steps slow");

  await threadRow(page, "Columns, Fake agent, harness-demo, Working")
    .or(threadRow(page, "Columns, Fake agent, Working"))
    .first()
    .waitFor();

  await openThread(page, "Widths");
  await messageOf(page).pressSequentially("not sent yet");

  const said = await ask(page, "Exporter");
  const listed = await dialogOf(page).getByRole("listitem").allInnerTexts();

  await press(page, "Remove all 3");
  await rowNamed(page, "Exporter").waitFor({ state: "detached" });
  await page.getByRole("button", { name: `Actions for “${PLAN}”` }).waitFor();

  const left = TREE.replace("3 Exporter | 4 Columns | 4 Widths | ", "");

  return [
    ...faults,
    ...differs(
      "what is lost",
      said.includes("Removing them too stops those that work and deletes text that is not sent."),
      true,
    ),
    ...differs("the one at work", listed[0]?.includes("working"), true),
    ...differs("the one with text", listed[1]?.includes("unsent text"), true),
    ...(await untilRows(page, left, "the rows without the three")),
  ];
}

async function meanwhile(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nunknown`);
  await settle(page);
  await say(page, "start-later real");
  await goTo(page, PLAN);
  await page.keyboard.press("Delete");
  await dialogOf(page).waitFor();

  const before = await dialogOf(page).innerText();

  await page.locator('[data-row][aria-label^="Newcomer,"]').waitFor();
  await dialogOf(page).getByRole("button", { name: "Remove", exact: true }).click();
  await dialogOf(page).getByRole("button", { name: "Remove both" }).waitFor();

  await press(page, "Remove both");
  await page.getByText("No threads yet").waitFor();

  return differs("it names no others before", before.includes("below it"), false);
}

async function small(page: Page): Promise<string[]> {
  await buildTree(page).catch(() => []);
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await ask(page, "Exporter");

  const outside = await dialogOf(page)
    .getByRole("button")
    .evaluateAll((all) => {
      return all.filter((one) => one.getBoundingClientRect().bottom > innerHeight).length;
    });

  return differs("buttons out of sight", outside, 0);
}

const CASES: Case[] = [
  { name: "only this one", play: onlyThis },
  { name: "all of them", play: all },
  { name: "one comes while it asks", play: meanwhile },
  { name: "the smallest window", look: SMALLEST, play: small },
];

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
