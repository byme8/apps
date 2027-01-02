import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { inApp, openPage } from "../app";
import { lacking, tabTo, untilFocused } from "../support/acting";
import { finishAll, inColumn } from "../support/board/acting";
import type { Case } from "../support/cases";
import { BESIDE, same } from "../support/threads";

const TITLE = "Exporter";
const COPY = "board-fork";
const BOX = `New thread with a copy of ${TITLE}`;
const WITHOUT = { env: { HARNESS_FAKE_WITHOUT_FORK: "fake,second-fake" } };

function original(page: Page): Locator {
  return page.locator(`[data-opens][aria-label^="Decide, ${TITLE}, "]`);
}

function box(page: Page): Locator {
  return page.getByRole("dialog", { name: BOX });
}

async function give(page: Page): Promise<string> {
  await finishAll(page, { Ends: "sort-ready" });
  await page.getByRole("button", { name: "New task", exact: true }).click();
  await untilFocused(page, "New task");
  await page.keyboard.type("board-goal");
  await page.keyboard.press("Enter");
  await original(page).waitFor();

  return (await original(page).getAttribute("aria-label")) ?? "";
}

async function shiftTwice(page: Page): Promise<void> {
  await page.keyboard.press("Shift");
  await page.keyboard.press("Shift");
}

async function byMouse(page: Page): Promise<string[]> {
  const before = await give(page);

  await original(page).hover();
  await page.getByRole("button", { name: `Fork ${TITLE}`, exact: true }).click();
  await untilFocused(page, BOX);

  const faults = same(
    "the main agent in the box of a fork",
    await box(page).getByText("Goes to Main agent").count(),
    0,
  );

  await page.keyboard.type(COPY);
  await page.keyboard.press("Enter");
  await inColumn(page, "working", COPY).waitFor();
  await box(page).waitFor({ state: "detached" });
  await untilFocused(page, before);
  faults.push(...same("the board stays", await page.getByTestId("board").count(), 1));

  const copy = page.locator(`[data-opens][aria-label*=", ${COPY}, "]`);
  const name = (await copy.getAttribute("aria-label")) ?? "";

  faults.push(...lacking(name, ["Working", COPY, `forked from ${TITLE}`]));
  await inColumn(page, "needsYou", COPY).getByText("Check").waitFor();

  const after = await original(page).getAttribute("aria-label");

  return [...faults, ...same("the original", after, before)];
}

async function byKeys(page: Page): Promise<string[]> {
  const before = await give(page);
  const typed = (): Promise<string> => page.locator("textarea:focus").inputValue();

  await original(page).focus();
  await tabTo(page, `Fork ${TITLE}`);
  await page.keyboard.press("Enter");
  await untilFocused(page, BOX);
  await page.keyboard.type("Another way");
  await page.keyboard.press("Escape");
  await untilFocused(page, before);

  await shiftTwice(page);
  await untilFocused(page, "New task");

  const faults = same("the box of the main thread", await typed(), "");

  await page.keyboard.press("Escape");
  await untilFocused(page, before);
  await tabTo(page, `Fork ${TITLE}`);
  await page.keyboard.press("Enter");
  await untilFocused(page, BOX);
  faults.push(...same("the kept text", await typed(), "Another way"));
  await shiftTwice(page);
  await box(page).waitFor({ state: "detached" });
  await untilFocused(page, before);

  return faults;
}

export const forking: Case[] = [
  { name: "a card is forked with the mouse", play: byMouse },
  { name: "a card is forked with the keys", play: byKeys },
];

export async function withoutForking(browser: Browser): Promise<string[]> {
  const found = await inApp(WITHOUT, async (app) => {
    const { page, faults, close } = await openPage(browser, app, BESIDE);

    await give(page);

    const fork = page.getByRole("button", { name: `Fork ${TITLE}`, exact: true });

    const reason = page.locator(
      `[aria-label="Fork ${TITLE}"][aria-description$="cannot copy a conversation"]`,
    );

    await reason.waitFor({ state: "attached" });
    faults.push(...same("Fork is disabled", await fork.getAttribute("aria-disabled"), "true"));
    await original(page).focus();
    await tabTo(page, `Fork ${TITLE}`);
    await page.keyboard.press("Enter");
    faults.push(...same("a box without forking", await box(page).count(), 0));
    await close();

    return faults;
  });

  return found.map((fault) => `without forking: ${fault}`);
}
