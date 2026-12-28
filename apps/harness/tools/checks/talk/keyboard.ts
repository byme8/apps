import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { ANSWER, focusedIn, rowOf, settle, tabTo, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { namesOf } from "../support/words/reading";

const LAYOUT = "Which layout should the window use?";
const PARTS = "Which parts should it show?";

async function typed(page: Page, message: string): Promise<void> {
  await untilFocused(page, "Message");
  await page.keyboard.type(message);
  await page.locator('button[aria-label="Send"]:enabled').waitFor();
  await page.keyboard.press("Enter");
}

async function isShown(page: Page, words: string): Promise<void> {
  await page.getByText(words).last().waitFor();
}

async function isAnswered(page: Page, title: string, words: string): Promise<string[]> {
  await isShown(page, words);

  const { name } = await namesOf(rowOf(page, title));
  const waits = /Needs (an answer|permission)/.test(name) ? [`the row still says "${name}"`] : [];

  await untilFocused(page, "Message");

  return waits;
}

async function isOn(page: Page, role: "radio" | "checkbox", name: string): Promise<boolean> {
  return page.getByRole(role, { name, exact: true }).isChecked();
}

async function withOption(page: Page): Promise<string[]> {
  await typed(page, "question");
  await untilFocused(page, ANSWER);
  await page.keyboard.press("Alt+Digit2");
  await settle(page);

  const letters = await page.getByRole("textbox", { name: ANSWER }).inputValue();
  const faults = letters === "" ? [] : [`Option+2 wrote ${JSON.stringify(letters)}`];

  await page.keyboard.press("Enter");

  return [...faults, ...(await isAnswered(page, "Question: Width", "You chose: Estimate."))];
}

async function withDigit(page: Page): Promise<string[]> {
  await typed(page, "question");
  await untilFocused(page, ANSWER);
  await tabTo(page, /^(Measure again|Estimate)$/, "Shift+Tab");
  await page.keyboard.press("1");
  await tabTo(page, "Submit");
  await page.keyboard.press("Enter");

  return isAnswered(page, "Question: Width", "You chose: Measure again.");
}

async function several(page: Page): Promise<string[]> {
  await typed(page, "questions");
  await untilFocused(page, `Your own answer to: ${LAYOUT}`);
  await page.keyboard.press("Alt+Digit2");
  await untilFocused(page, `Your own answer to: ${PARTS}`);
  await page.keyboard.press("Alt+Digit1");
  await page.keyboard.type("a clock");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("and a map");
  await page.keyboard.press("Enter");

  const faults = await isAnswered(page, "Question: Layout, Parts", "The layout is Rows, with:");
  const reply = await page.getByText("The layout is Rows, with:").last().innerText();
  const isWhole = /Sidebar,\s+a clock\s+and a map/.test(reply);

  return [...faults, ...(isWhole ? [] : [`the agent was told ${JSON.stringify(reply)}`])];
}

async function arrows(page: Page): Promise<string[]> {
  const faults: string[] = [];

  const note = (isRight: boolean, fault: string): void => {
    faults.push(...(isRight ? [] : [fault]));
  };

  await typed(page, "questions");
  await untilFocused(page, ANSWER);
  await tabTo(page, "Columns", "Shift+Tab");
  await page.keyboard.press("ArrowDown");
  await settle(page);
  note(await isOn(page, "radio", "Rows"), "Down does not pick the next choice");
  note((await focusedIn(page)) === "Rows", "Down does not move the focus, or goes on");
  await page.keyboard.press("ArrowUp");
  await settle(page);
  note(await isOn(page, "radio", "Columns"), "Up does not pick the previous choice");
  await tabTo(page, "Next question");
  await page.keyboard.press("Enter");
  await untilFocused(page, `Your own answer to: ${PARTS}`);
  await tabTo(page, "Sidebar", "Shift+Tab");
  await page.keyboard.press("Space");
  await settle(page);
  note(await isOn(page, "checkbox", "Sidebar"), "Space does not tick");
  await page.keyboard.press("ArrowDown");
  await settle(page);
  note((await focusedIn(page)) === "Tabs", "Down does not move between checkboxes");
  note(!(await isOn(page, "checkbox", "Tabs")), "Down ticks a checkbox");
  await tabTo(page, "Back");
  await page.keyboard.press("Enter");
  await untilFocused(page, `Your own answer to: ${LAYOUT}`);
  note(await isOn(page, "radio", "Columns"), "Back does not show the earlier answer");

  return faults;
}

async function declines(page: Page): Promise<string[]> {
  await typed(page, "question");
  await untilFocused(page, ANSWER);
  await tabTo(page, "Decline", "Shift+Tab");
  await page.keyboard.press("Enter");

  return isAnswered(page, "Question: Width", "All right, I measure again");
}

async function permits(page: Page): Promise<string[]> {
  await typed(page, "edit");
  await isShown(page, "Allow this change?");

  const isLeft = (await focusedIn(page)) === "Message";

  await tabTo(page, "Yes", "Shift+Tab");
  await page.keyboard.press("Enter");

  const faults = await isAnswered(page, "Edit src/list/scroll.rs", "Done. The list no longer");

  return [...(isLeft ? [] : ["a permission took the focus"]), ...faults];
}

async function walks(page: Page): Promise<string[]> {
  await typed(page, "permissions");
  await isShown(page, "Request 1 of 2");
  await tabTo(page, "Next request", "Shift+Tab");
  await page.keyboard.press("Enter");
  await isShown(page, "Request 2 of 2");
  await tabTo(page, "No");
  await page.keyboard.press("Enter");
  await isShown(page, "Allow this change?");
  await page.getByText("Request 1 of").waitFor({ state: "hidden" });
  await tabTo(page, "Yes", "Shift+Tab");
  await page.keyboard.press("Enter");
  await isShown(page, "Rejected");

  return isAnswered(page, "Edit src/list/scroll.rs", "Thank you, both are answered.");
}

const CASES: Case[] = [
  { name: "a question with Option+2 and Enter", play: withOption },
  { name: "a question with Tab, a digit and Submit", play: withDigit },
  { name: "two questions, one with an own answer", play: several },
  { name: "arrows, Space and Back", play: arrows },
  { name: "Decline", play: declines },
  { name: "a permission with Tab and Enter", play: permits },
  { name: "two permissions with Next request", play: walks },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
