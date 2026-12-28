import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say } from "../app";
import { settle, tabTo, untilFocused } from "../support/acting";
import { is, sentTo } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { messageOf, same } from "../support/threads";

const HEAD = "[data-request-head]";
const PERMITS = "Fake agent is waiting for your permission";
const ASKS = "Fake agent has a question for you";
const BEHIND = "and then this";

async function isOpen(page: Page, isWanted: boolean): Promise<void> {
  await page.locator(`${HEAD}[aria-expanded="${isWanted}"]`).waitFor();
}

function choices(page: Page): Promise<number> {
  return page.getByRole("button", { name: "Yes", exact: true }).count();
}

async function byHead(page: Page, { room }: App): Promise<string[]> {
  await say(page, "permissions");
  await isOpen(page, true);
  await settle(page);

  const open = await choices(page);

  await page.locator(HEAD).click({ position: { x: 200, y: 20 } });
  await isOpen(page, false);

  const folded = await choices(page);

  await page.locator(HEAD).click({ position: { x: 200, y: 20 } });
  await isOpen(page, true);
  await messageOf(page).focus();
  await tabTo(page, /^Permission: /, "Shift+Tab");
  await page.keyboard.press("Enter");
  await isOpen(page, false);
  await page.keyboard.press("Space");
  await isOpen(page, true);
  await page.keyboard.press("Enter");
  await isOpen(page, false);
  await messageOf(page).focus();
  await page.keyboard.type(BEHIND);
  await page.keyboard.press("Enter");
  await page.getByRole("region", { name: "1 waiting" }).getByText(BEHIND).waitFor();

  return [
    ...same("the choices of the open one", open, 1),
    ...same("the choices of the folded one", folded, 0),
    ...same("the text in the box", await messageOf(page).inputValue(), ""),
    ...(await is("what the agent got", () => sentTo(room).length, 1)),
  ];
}

async function toPermission(page: Page): Promise<string[]> {
  await say(page, "permissions");
  await isOpen(page, true);
  await settle(page);
  await page.getByRole("button", { name: "Next request", exact: true }).click();
  await page.getByText("Request 2 of 2").waitFor();
  await page.locator(HEAD).click({ position: { x: 200, y: 20 } });
  await isOpen(page, false);
  await page.getByRole("button", { name: PERMITS, exact: true }).click();
  await isOpen(page, true);
  await page.getByText("Request 1 of 2").waitFor();

  return same("its choices", await choices(page), 1);
}

async function toQuestion(page: Page): Promise<string[]> {
  await say(page, "question");
  await isOpen(page, true);
  await settle(page);
  await page.locator(HEAD).click({ position: { x: 200, y: 20 } });
  await isOpen(page, false);
  await messageOf(page).focus();
  await tabTo(page, ASKS);
  await page.keyboard.press("Enter");
  await isOpen(page, true);
  await untilFocused(page, /^Your own answer to: /);

  return [];
}

const CASES: Case[] = [
  { name: "the head folds, and a message goes", play: byHead },
  { name: "the line leads to a permission", play: toPermission },
  { name: "the line leads to a question", play: toQuestion },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
