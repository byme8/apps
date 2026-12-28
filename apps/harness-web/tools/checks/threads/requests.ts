import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { allow, ANSWER, focusedIn, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { newThread, openThread, same, threadRow } from "../support/threads";

const PARTS = "Your own answer to: Which parts should it show?";
const EDITED = "Done. The list no longer jumps";

async function ask(page: Page, title: string, layout: string): Promise<void> {
  await say(page, `${title}\nquestions`);
  await page.getByRole("radio", { name: layout, exact: true }).click();
  await page.getByRole("textbox", { name: PARTS }).waitFor();
}

async function halfAnswered(page: Page): Promise<string[]> {
  const field = page.getByRole("textbox", { name: ANSWER });
  const tabs = page.getByRole("checkbox", { name: "Tabs", exact: true });

  await ask(page, "One", "Columns");
  await tabs.click();
  await field.fill("a clock");
  await newThread(page);
  await ask(page, "Two", "Rows");
  await field.fill("a bell");

  const faults: string[] = [];

  for (const [title, own, isTicked] of [
    ["One", "a clock", true],
    ["Two", "a bell", false],
    ["One", "a clock", true],
  ] as const) {
    await openThread(page, title);
    await settle(page);

    faults.push(
      ...same(`the question shown in ${title}`, await field.getAttribute("aria-label"), PARTS),
      ...same(`the own answer in ${title}`, await field.inputValue(), own),
      ...same(`the tick in ${title}`, await tabs.isChecked(), isTicked),
    );
  }

  await page.getByRole("button", { name: "Submit", exact: true }).click();
  await page.getByText("The layout is Columns, with: Tabs, a clock").waitFor();
  await openThread(page, "Two");
  await page.getByRole("button", { name: "Submit", exact: true }).click();
  await page.getByText("The layout is Rows, with: a bell").waitFor();

  return faults;
}

async function answeredAndLeft(page: Page): Promise<string[]> {
  await say(page, "Other\nedit");
  await page.getByRole("button", { name: "Yes", exact: true }).waitFor();
  await newThread(page);
  await say(page, "Edited\nedit");
  await allow(page);
  await threadRow(page, "Other").click();
  await openThread(page, "Edited");
  await page.getByText(EDITED).waitFor();
  await openThread(page, "Other");
  await settle(page);

  const isAsked = await page.getByRole("button", { name: "Yes", exact: true }).isVisible();

  return isAsked ? [] : ["the answer went to the thread that was opened"];
}

async function byEnter(page: Page): Promise<string[]> {
  await say(page, "Asked\nquestion");
  await page.getByRole("textbox", { name: ANSWER }).waitFor();
  await newThread(page);
  await threadRow(page, "Asked").click();
  await settle(page);

  const byClick = await focusedIn(page);

  await page.keyboard.press("Enter");
  await settle(page);

  const byKey = await focusedIn(page);

  return [
    ...same("a click left the focus on the row", byClick.startsWith("Asked,"), true),
    ...same("Enter went to the answer", ANSWER.test(byKey), true),
  ];
}

const CASES: Case[] = [
  { name: "two threads with half an answer", play: halfAnswered },
  { name: "an answer just before a switch", play: answeredAndLeft },
  { name: "Enter on a thread that asks", play: byEnter },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
