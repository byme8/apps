import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { cardOf, is, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { newThread, openThread, threadRow, untilOpen } from "../support/threads";

const PLAN = "Plan the release";

function titleOf(page: Page): Promise<string> {
  return page.getByRole("heading", { level: 1 }).innerText();
}

function row(page: Page, name: string): Locator {
  return cardOf(page).getByRole("button", { name, exact: true });
}

async function choose(page: Page, title: string, item: string): Promise<void> {
  await threadRow(page, title).click({ button: "right" });
  await page.getByRole("menuitem", { name: item }).click();
}

async function creator(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-thread`);
  await untilIdle(page, "It works on its own now.");
  await openThread(page, "Exporter");
  await row(page, `Started by “${PLAN}”`).click();
  await untilOpen(page, PLAN);

  const faults = await is("the creator is open", () => titleOf(page), PLAN);

  await openThread(page, "Exporter");
  await choose(page, PLAN, "Remove");
  await page.getByRole("button", { name: "Remove only this one" }).click();
  await threadRow(page, PLAN).waitFor({ state: "detached" });

  return [
    ...faults,
    ...(await is(
      "it still tells",
      () => cardOf(page).getByText(`Started by “${PLAN}”`).count(),
      1,
    )),
    ...(await is("but opens nothing", () => row(page, `Started by “${PLAN}”`).count(), 0)),
  ];
}

async function settled(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nunknown`);
  await untilIdle(page, "I am a fake agent");
  await newThread(page);
  await say(page, "Other\nunknown");
  await untilIdle(page, "I am a fake agent");
  await choose(page, PLAN, "Settle");
  await page.getByRole("button", { name: /^Settled/ }).click();
  await threadRow(page, PLAN).click();

  const faults = await is("its card says so", () => row(page, "Settled. Bring back").count(), 1);

  await row(page, "Settled. Bring back").click();

  return [
    ...faults,
    ...(await is("the row goes", () => row(page, "Settled. Bring back").count(), 0)),
    ...(await is("the thread stays open", () => titleOf(page), PLAN)),
  ];
}

async function notes(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\ngroup-again`);
  await page.getByRole("treeitem", { name: /^release/ }).waitFor();
  await say(page, "start-in-group");
  await openThread(page, "Exporter");

  const none = cardOf(page).getByText("None", { exact: true });
  const faults = await is("None at first", () => none.count(), 1);

  await cardOf(page)
    .getByRole("button", { name: /^Notes of “release”/ })
    .click();

  await page.getByRole("textbox", { name: "Notes" }).fill("On Friday.");
  await page.getByRole("button", { name: "Save" }).click();
  await page.getByRole("alertdialog").waitFor({ state: "detached" });
  await settle(page);

  return [
    ...faults,
    ...(await is("not None any more", () => none.count(), 0)),
    ...(await is("the row stays", () => row(page, "Notes of “release”").count(), 1)),
  ];
}

const CASES: Case[] = [
  { name: "the thread that started it", look: WIDE, play: creator },
  { name: "a settled thread", look: WIDE, play: settled },
  { name: "the notes of its group", look: WIDE, play: notes },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
