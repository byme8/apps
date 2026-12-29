import type { Page } from "../../../../web/node_modules/@playwright/test";
import type { App } from "../../app";
import { settle, tabTo, untilFocused } from "../acting";
import { framesIn, showPage } from "../pages/shown";
import { openShell, untilInShell, untilShown } from "../terminal/shell";
import { messageOf, NEW, same, threadRow } from "../threads";
import { isGone, KEY, opens, opensByKey, view } from "./view";

const WEEK = /^Weekly: 40% left, 14% of the window left, resets in 1d 0h$/;
const POINTED = ["Plan", "Fake Max", "Left", "40%", "Resets", "Even pace", "14% left by now"];
const PAGE = "<h1>A page</h1><p>Words of the page</p>";

export async function keyOpensAndCloses(page: Page): Promise<string[]> {
  await messageOf(page).focus();

  for (const key of ["Escape", KEY]) {
    await opensByKey(page);

    await page.waitForFunction(() => document.activeElement?.matches("[data-usage]"));
    await page.keyboard.press(key);
    await isGone(page);
  }

  await threadRow(page, NEW).focus();
  await opensByKey(page);
  await page.keyboard.press("Escape");
  await view(page).waitFor({ state: "detached" });
  await untilFocused(page, /^New thread/);

  return [];
}

export async function dragStays(page: Page): Promise<string[]> {
  await opens(page);

  const { x = 0, y = 0 } = (await view(page).getByText("62%").boundingBox()) ?? {};

  await page.mouse.move(x + 5, y + 5);
  await page.mouse.down();
  await page.mouse.move(4, 4, { steps: 5 });
  await page.mouse.up();
  await settle(page);

  const isOpen = await view(page).isVisible();

  await page.mouse.click(4, 4);

  return [...same("the view after a drag out of it", isOpen, true), ...(await isGone(page))];
}

export async function barTells(page: Page): Promise<string[]> {
  const popup = page.locator('[data-slot="usage-popup"][data-open]');
  const bar = view(page).getByRole("img", { name: WEEK });

  const told = async (): Promise<string[]> => {
    await popup.waitFor();

    const words = (await popup.innerText()).split("\n").map((word) => word.trim());

    return same(
      "the popover",
      POINTED.filter((word) => words.includes(word)),
      POINTED,
    );
  };

  await messageOf(page).focus();
  await opensByKey(page);
  await bar.hover();

  const faults = await told();

  await page.keyboard.press(KEY);
  await isGone(page);
  await page.mouse.move(4, 4);
  await opensByKey(page);
  await tabTo(page, WEEK);
  faults.push(...(await told()));
  await page.keyboard.press("Escape");

  return [...faults, ...(await isGone(page))];
}

export async function fromAPage(page: Page, app: App): Promise<string[]> {
  await threadRow(page, NEW).waitFor();
  await showPage(page, app, PAGE);
  await settle(page);
  await page.getByRole("tree", { name: "Threads" }).locator('[aria-selected="true"]').focus();
  await framesIn(page, "conversation").contentFrame().getByText("Words of the page").click();
  await opensByKey(page);
  await page.keyboard.press("Escape");

  return isGone(page);
}

async function inTheTerminal(page: Page): Promise<string[]> {
  await openShell(page);
  await page.keyboard.type("echo not-run");
  await untilShown(page, "echo not-run");
  await page.keyboard.press("Control+u");
  await untilShown(page, /(^|\n)% *\s*$/);

  const isOpen = await view(page).isVisible();

  await untilInShell(page);

  return same("the view after Ctrl+U in the terminal", isOpen, false);
}

export async function onWindows(page: Page): Promise<string[]> {
  const faults = await inTheTerminal(page);

  await messageOf(page).focus();
  await page.keyboard.press("Control+u");
  await view(page).waitFor();
  await page.keyboard.press("Control+u");

  return [...faults, ...(await isGone(page))];
}

export async function onAMac(page: Page): Promise<string[]> {
  const faults = await inTheTerminal(page);

  await page.keyboard.press("Meta+u");
  await view(page).waitFor();
  await page.keyboard.press("Meta+u");
  await view(page).waitFor({ state: "detached" });
  await untilInShell(page);

  return faults;
}

export function asOnWindows(): void {
  Object.defineProperty(navigator, "platform", { get: () => "Win32" });
}
