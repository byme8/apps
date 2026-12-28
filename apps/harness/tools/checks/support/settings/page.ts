import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import type { App, Opened } from "../../app";
import { pageOf } from "../windows";

const SHADE_MS = 2_500;

export async function openSettings(page: Page, app: App, browser: Browser): Promise<Opened> {
  await page.keyboard.press("ControlOrMeta+,");

  const settings = await pageOf(browser, app, "settings");

  await settings.page.getByRole("heading", { name: "Harnesses" }).waitFor();

  return settings;
}

export async function linesOf(page: Page, section: string): Promise<string[]> {
  const text = await page.getByRole("region", { name: section, exact: true }).innerText();
  const [, ...lines] = text.split("\n").filter((line) => line.trim() !== "");

  return lines;
}

export function selectOf(page: Page) {
  return page.getByRole("combobox", { name: /^Permission mode for Fake agent/ });
}

export async function choose(page: Page, mode: string): Promise<void> {
  await selectOf(page).click();
  await page.getByRole("option", { name: mode, exact: true }).click();
  await page.getByRole("combobox", { name: `Permission mode for Fake agent: ${mode}` }).waitFor();
  await page.getByRole("listbox").waitFor({ state: "hidden" });
}

export async function untilWorn(pages: Page[], isDark: boolean): Promise<void> {
  const shade = isDark ? "html.dark" : "html:not(.dark)";

  await Promise.all(
    pages.map((page) => {
      return page.locator(shade).waitFor({ state: "attached", timeout: SHADE_MS });
    }),
  );
}
