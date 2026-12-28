import type { Locator, Page } from "../../../web/node_modules/@playwright/test";
import { namesOf } from "./words/reading";

const MOST_TABS = 60;
const SETTLE_MS = 400;
const NOTHING = "(nothing was copied)";

export const PANEL = /^(Permission|Question|Layout|Parts|Width)\b/;
export const ANSWER = /^Your own answer to: /;

export function panelOf(page: Page): Locator {
  return page.locator("main").getByRole("group", { name: PANEL }).first();
}

export function rowOf(page: Page, title: string): Locator {
  return page.locator("[data-entry]").getByRole("button", { name: title }).last();
}

export function replyOf(page: Page, words: string): Locator {
  return page.locator('[data-entry][data-kind="text"]').getByText(words).last();
}

export function settle(page: Page): Promise<void> {
  return page.waitForTimeout(SETTLE_MS);
}

export async function allow(page: Page): Promise<void> {
  const yes = page.getByRole("button", { name: "Yes", exact: true });

  await yes.waitFor();
  await settle(page);
  await yes.click();
}

export async function focusedIn(page: Page): Promise<string> {
  const focused = page.locator("*:focus");

  return (await focused.count()) === 0 ? "" : (await namesOf(focused.last())).name;
}

export async function untilFocused(page: Page, name: string | RegExp): Promise<void> {
  const isWanted = (found: string): boolean => {
    return typeof name === "string" ? found === name : name.test(found);
  };

  for (let look = 0; look < MOST_TABS; look += 1) {
    if (isWanted(await focusedIn(page))) {
      return;
    }

    await page.waitForTimeout(50);
  }

  throw new Error(`the focus is on "${await focusedIn(page)}" and not on ${String(name)}`);
}

export async function tabTo(page: Page, name: string | RegExp, key = "Tab"): Promise<void> {
  const passed: string[] = [];

  for (let pressed = 0; pressed < MOST_TABS; pressed += 1) {
    const found = await focusedIn(page);

    if (typeof name === "string" ? found === name : name.test(found)) {
      return;
    }

    passed.push(found);
    await page.keyboard.press(key);
  }

  const known = [...new Set(passed)].map((one) => JSON.stringify(one.slice(0, 40)));

  throw new Error(`${key} does not reach ${String(name)}, only ${known.join(", ")}`);
}

export async function emptyClipboard(page: Page): Promise<void> {
  await page.evaluate((nothing) => navigator.clipboard.writeText(nothing), NOTHING);
}

export async function copied(page: Page): Promise<string> {
  await emptyClipboard(page);
  await page.keyboard.press("ControlOrMeta+c");
  await page.waitForTimeout(100);

  return clipboardOf(page);
}

export function clipboardOf(page: Page): Promise<string> {
  return page.evaluate(() => navigator.clipboard.readText());
}

export async function topOf(row: Locator): Promise<number> {
  return row.evaluate((element) => element.getBoundingClientRect().top);
}

export async function isInView(row: Locator): Promise<boolean> {
  return row.evaluate((element) => {
    const { top, bottom } = element.getBoundingClientRect();
    const view = document.querySelector('[data-testid="conversation"]')?.getBoundingClientRect();

    return view !== undefined && bottom <= view.bottom + 1 && top >= view.top - 1;
  });
}

export function lacking(text: string, wanted: string[]): string[] {
  let at = 0;

  return wanted.flatMap((words) => {
    const found = text.indexOf(words, at);

    at = found < 0 ? at : found + words.length;

    return found < 0 ? [`the clipboard lacks ${JSON.stringify(words)}, or in this order`] : [];
  });
}
