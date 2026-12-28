import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { answeredThreads, listOf, same, threadRow } from "../support/threads";

async function onTheTitle(page: Page): Promise<string[]> {
  await answeredThreads(page, ["A"]);

  const title = page.getByRole("button", { name: "Actions for “A”" });
  const menu = page.getByRole("menu");
  const dialog = page.getByRole("alertdialog", { name: "Rename thread" });

  for (const key of ["Enter", " ", "Shift+F10", "ContextMenu"]) {
    await title.focus();
    await page.keyboard.press(key);
    await menu.waitFor();
    await page.keyboard.press("Escape");
    await menu.waitFor({ state: "hidden" });
    await untilFocused(page, "Actions for “A”");
  }

  await page.keyboard.press("F2");
  await dialog.waitFor();
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "hidden" });
  await title.click();
  await menu.waitFor();
  await page.keyboard.press("Escape");
  await menu.waitFor({ state: "hidden" });
  await title.dblclick();
  await dialog.waitFor();
  await settle(page);

  return same("menus beside the dialog", await menu.count(), 0);
}

async function longList(page: Page): Promise<string[]> {
  await page.setViewportSize({ width: 1000, height: 380 });

  const titles = Array.from({ length: 14 }, (_, at) => `Number ${at}`);

  await answeredThreads(page, titles);
  await listOf(page).evaluate((list) => list.scrollTo(0, list.scrollHeight));
  await threadRow(page, "Number 13").focus();
  await listOf(page).evaluate((list) => list.scrollTo(0, list.scrollHeight));
  await page.keyboard.press("Shift+F10");

  const menu = page.getByRole("menu", { name: "Actions for “Number 13”" });

  await menu.waitFor();

  const row = await threadRow(page, "Number 13").boundingBox();
  const popup = await menu.boundingBox();

  await page.keyboard.press("Escape");
  await page.keyboard.press("End");
  await settle(page);

  const gap = Math.abs((popup?.y ?? 0) - (row?.y ?? 0) - (row?.height ?? 0));

  const isLastShown = await threadRow(page, "Number 0").evaluate((last) => {
    const list = last.closest('[role="tree"]')?.getBoundingClientRect();

    return last.getBoundingClientRect().bottom <= (list?.bottom ?? 0) + 1;
  });

  return [
    ...(gap > 12 ? [`the menu lies ${Math.round(gap)} px from its row`] : []),
    ...(isLastShown ? [] : ["End does not bring the last row into view"]),
  ];
}

const CASES: Case[] = [
  { name: "the title", play: onTheTitle },
  { name: "the menu key in a long list", play: longList },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
