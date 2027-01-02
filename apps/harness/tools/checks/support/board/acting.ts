import type { Locator, Page } from "../../../../web/node_modules/@playwright/test";
import { say } from "../../app";
import { settle } from "../acting";
import { newThread, threadRow } from "../threads";

const STEPS = 8;

export function cardOf(page: Page, title: string): Locator {
  const named = page.locator("[data-opens]").getByText(title, { exact: true });

  return page.locator("[data-card]").filter({ has: named });
}

export function inColumn(page: Page, column: string, title: string): Locator {
  return page.locator(`[data-column=${column}]`).locator(cardOf(page, title));
}

export function openerOf(page: Page, title: string): Locator {
  return cardOf(page, title).locator("[data-opens]");
}

export async function finishAll(page: Page, scenarios: Record<string, string>): Promise<void> {
  for (const [at, [title, scenario]] of Object.entries(scenarios).entries()) {
    if (at > 0) {
      await newThread(page);
    }

    await say(page, `${title}\n${scenario}`);
    await threadRow(page, title).waitFor();
    await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  }

  await newThread(page);
  await page.getByRole("button", { name: "Apparatus", exact: true }).click();
  await page.getByTestId("board").waitFor();
}

export async function holdOver(page: Page, title: string, column: string): Promise<void> {
  await cardOf(page, title).scrollIntoViewIfNeeded();
  await settle(page);

  const from = await cardOf(page, title).boundingBox();
  const to = await page.locator(`[data-column=${column}]`).boundingBox();

  if (!from || !to) {
    throw new Error(`no card ${title} or no column ${column}`);
  }

  await page.mouse.move(from.x + 30, from.y + 15);
  await page.mouse.down();
  await page.mouse.move(from.x + 60, from.y + 40, { steps: STEPS });
  await page.mouse.move(to.x + to.width / 2, from.y + 60, { steps: STEPS });
}

export async function dragTo(page: Page, title: string, column: string): Promise<void> {
  await holdOver(page, title, column);
  await page.mouse.up();
  await settle(page);
}

export async function openMenu(page: Page, title: string): Promise<void> {
  await cardOf(page, title).hover();
  await page.getByRole("button", { name: `Move ${title} to`, exact: true }).click();
  await page.getByRole("menu").waitFor();
}

export async function moveBy(page: Page, title: string, place: string): Promise<void> {
  await openMenu(page, title);
  await page.getByRole("menuitem", { name: place, exact: true }).click();
  await page.getByRole("menu").waitFor({ state: "detached" });
}
