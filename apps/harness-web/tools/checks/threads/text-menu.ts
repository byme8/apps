import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { clipboardOf, emptyClipboard, settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { messageOf, same } from "../support/threads";

const ENTRIES = ["Undo", "Redo", "Cut", "Copy", "Paste", "Delete", "Select all"];
const MOST_REDOS = 2;

async function offered(page: Page): Promise<string[]> {
  await page.keyboard.press("Shift+F10");

  const items = page.getByRole("menuitem");

  await items.first().waitFor();

  const enabled: string[] = [];

  for (const name of ENTRIES) {
    const item = page.getByRole("menuitem", { name });

    if ((await item.getAttribute("aria-disabled")) !== "true") {
      enabled.push(name);
    }
  }

  return enabled;
}

async function choose(page: Page, field: Locator, name: string): Promise<void> {
  if ((await page.getByRole("menu").count()) === 0) {
    await field.click({ button: "right" });
  }

  await page.getByRole("menuitem", { name }).click();
  await page.getByRole("menu").waitFor({ state: "hidden" });
  await settle(page);
}

async function undoing(page: Page, field: Locator): Promise<string[]> {
  await choose(page, field, "Delete");

  const deleted = await field.inputValue();

  await choose(page, field, "Undo");

  const undone = await field.inputValue();

  for (let time = 0; time < MOST_REDOS && (await field.inputValue()) !== ""; time += 1) {
    await choose(page, field, "Redo");
  }

  return [
    ...same("the field after Delete", deleted, ""),
    ...(undone === "" ? ["Undo brings nothing back"] : []),
    ...same("the field after Redo", await field.inputValue(), ""),
  ];
}

async function each(page: Page, app: App, field: Locator): Promise<string[]> {
  await field.fill("");
  await field.pressSequentially("one two");

  const typed = await offered(page);

  await choose(page, field, "Select all");

  const selected = await offered(page);

  await emptyClipboard(page);
  await choose(page, field, "Copy");

  const copied = await clipboardOf(page);
  const faults = await undoing(page, field);

  await field.fill("three");
  await choose(page, field, "Select all");
  await choose(page, field, "Cut");

  const cut = [await field.inputValue(), await clipboardOf(page)];

  await choose(page, field, "Paste");
  await app.hear("paste");

  const isFocused = await field.evaluate((element) => element === document.activeElement);

  return [
    ...faults,
    ...same("the entries without a selection", typed, ["Undo", "Paste", "Select all"]),
    ...same("the entries over a selection", selected.length >= 6, true),
    ...same("the clipboard after Copy", copied, "one two"),
    ...same("the field and the clipboard after Cut", cut, ["", "three"]),
    ...same("the field has the focus at the end", isFocused, true),
  ];
}

async function inMessage(page: Page, app: App): Promise<string[]> {
  const faults = await each(page, app, messageOf(page));

  await messageOf(page).fill("by key");
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menu", { name: "Text" }).waitFor();
  await page.keyboard.press("Escape");
  await untilFocused(page, "Message");

  return faults;
}

async function inDialog(page: Page, app: App): Promise<string[]> {
  await page.getByRole("button", { name: "Actions for “New thread”" }).focus();
  await page.keyboard.press("F2");

  const field = page.getByRole("textbox", { name: "Name" });

  await field.waitFor();

  const faults = await each(page, app, field);

  return [...faults, ...same("the dialog", await page.getByRole("alertdialog").count(), 1)];
}

async function elsewhere(page: Page): Promise<string[]> {
  await page.evaluate(() => {
    const seen = window as unknown as { isOld: boolean; own: number };

    seen.isOld = true;
    seen.own = 0;

    window.addEventListener("contextmenu", (event) => {
      seen.own += event.defaultPrevented ? 0 : 1;
    });
  });

  for (const place of ["header", "aside", '[data-testid="conversation"]', "main textarea"]) {
    await page
      .locator(place)
      .first()
      .click({ button: "right", position: { x: 40, y: 8 }, force: true });

    await page.keyboard.press("Escape");
  }

  await page.keyboard.press("ControlOrMeta+r");
  await settle(page);

  const [isOld, own] = await page.evaluate(() => {
    const seen = window as unknown as { isOld: boolean; own: number };

    return [seen.isOld, seen.own];
  });

  return [...same("the page after Cmd+R", isOld, true), ...same("menus of the web view", own, 0)];
}

const CASES: Case[] = [
  { name: "the message field", play: inMessage },
  { name: "the name of a thread", play: inDialog },
  { name: "elsewhere, and Cmd+R", play: elsewhere },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 1);
}
