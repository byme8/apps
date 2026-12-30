import { join } from "node:path";

import type { Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { settle } from "./acting";

export const LIST = "file-demo/src/list.rs";
export const NOTES = "file-demo/list.md";
export const LINE_300 = 8 + 299 * 18;

export function sidePanel(page: Page): Locator {
  return page
    .locator("aside")
    .filter({ has: page.getByRole("button", { name: "Close the panel" }) });
}

export function contentOf(page: Page): Locator {
  return sidePanel(page).getByRole("region", { name: /^Content of / });
}

export function pathIn(page: Page, title: string, path: string): Locator {
  const row = page.locator("[data-entry]").getByRole("button", { name: title }).last();

  return row.getByRole("link", { name: path, exact: true });
}

export async function readFiles(page: Page): Promise<void> {
  await say(page, "files");
  await untilIdle(page, "The list measures its rows again when its width changes.");
  await settle(page);
}

export async function openList(page: Page): Promise<void> {
  await pathIn(page, `Read ${LIST}`, LIST).click();
  await contentOf(page).locator(".numbered").first().waitFor();
}

export function scrolled(page: Page): Promise<number> {
  return contentOf(page).evaluate((view) => Math.round(view.scrollTop));
}

export async function scrollTo(page: Page, top: number): Promise<void> {
  await contentOf(page).evaluate((view, wanted) => view.scrollTo(0, wanted), top);
  await settle(page);
}

export function fileOf({ room }: App, name: string): string {
  return join(room.folder, name);
}

export function nameOf(page: Page): Promise<string | null> {
  return sidePanel(page).getByRole("heading").first().getAttribute("aria-label");
}

export async function text(page: Page): Promise<string> {
  return (await contentOf(page).locator("code").allTextContents()).join("");
}

export function button(page: Page, name: string) {
  return sidePanel(page).getByRole("button", { name, exact: true });
}

export function count(page: Page) {
  return () => sidePanel(page).count();
}
