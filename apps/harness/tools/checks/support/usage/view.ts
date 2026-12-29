import type { Page } from "../../../../web/node_modules/@playwright/test";
import { untilFocused } from "../acting";
import { messageOf } from "../threads";

export const KEY = "ControlOrMeta+u";

export const view = (page: Page) => page.getByRole("dialog", { name: "Usage" });

export async function opens(page: Page): Promise<void> {
  await messageOf(page).focus();
  await page.getByRole("button", { name: "Usage", exact: true }).click();
  await view(page).waitFor();
}

export async function isGone(page: Page): Promise<string[]> {
  await view(page).waitFor({ state: "detached" });
  await untilFocused(page, "Message");

  return [];
}

export async function opensByKey(page: Page): Promise<void> {
  await page.keyboard.press(KEY);
  await view(page).waitFor();
}
