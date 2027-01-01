import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type Room, say, type Start, untilIdle } from "../app";
import { rowOf, settle } from "./acting";
import { same } from "./threads";

const LONGEST_MS = 6_000;
const LOOK_AGAIN_MS = 60;

export const WIDE = { width: 1280, height: 800 };
export const SMALLEST = { width: 480, height: 360 };
export const SECOND: Start = { env: { HARNESS_FAKE_SECOND: "ready" } };
export const QUIET = "A sub-agent takes no messages. Write to the thread instead.";

export function sentTo(room: Room, folder = ""): string[] {
  const sessions = join(room.data, "sessions", folder);
  const files = existsSync(sessions) ? readdirSync(sessions).sort() : [];

  return files
    .filter((file) => file.endsWith(".jsonl"))
    .flatMap((file) => readFileSync(join(sessions, file), "utf8").trim().split("\n"))
    .map((line) => (JSON.parse(line) as { said?: string }).said)
    .filter((said) => said !== undefined);
}

export async function select(page: Page, words: string): Promise<void> {
  await settle(page);
  const reply = page.locator('[data-entry][data-kind="text"]').getByText(words).last();

  await reply.click({ clickCount: 3 });
}

export async function comment(page: Page, text: string): Promise<void> {
  const field = page.getByRole("textbox", { name: "Comment", exact: true });

  await field.waitFor();
  await field.pressSequentially(text);
  await field.press("Enter");
  await page.getByRole("dialog", { name: "Cite" }).waitFor({ state: "detached" });
}

export async function cite(page: Page, words: string, text = ""): Promise<void> {
  await select(page, words);
  await page.getByRole("button", { name: "Cite", exact: true }).click();
  await comment(page, text);
}

export async function citedIn(scope: Page | Locator): Promise<string[]> {
  const cards = await scope.getByRole("group", { name: /^Citation \d/ }).all();

  return Promise.all(cards.map(async (card) => (await card.getAttribute("aria-label")) ?? ""));
}

export function stackOf(page: Page): Locator {
  const written = page.locator("[data-comment]");

  return page.getByRole("group", { name: "Citations", exact: true }).filter({ has: written });
}

export function cardOf(page: Page): Locator {
  return page.getByRole("complementary", { name: "Thread details" });
}

export function overOf(page: Page): Locator {
  return page.getByRole("dialog", { name: "Thread details" });
}

export function runOf(page: Page): Locator {
  return page.getByRole("region", { name: "Sub-agent" });
}

export function subAgent(page: Page, name: string): Locator {
  return page.getByRole("button", { name: new RegExp(`^${name},`) });
}

export async function openOptions(page: Page): Promise<Locator> {
  await page.getByRole("button", { name: /^Options: / }).click();

  const picker = page.getByRole("dialog", { name: "Options" });

  await picker.waitFor();

  return picker;
}

export async function showAgent(picker: Locator, name: string): Promise<void> {
  await picker
    .getByRole("listbox", { name: "Provider" })
    .getByRole("option", { name, exact: true })
    .click();
}

export async function pickModel(page: Page, name: string): Promise<void> {
  const picker = await openOptions(page);

  await showAgent(picker, name.startsWith("Second") ? "Second fake agent" : "Fake agent");

  await picker.getByRole("listbox", { name: "Model" }).getByRole("option", { name }).click();
  await settle(page);
  await page.keyboard.press("Escape");
  await picker.waitFor({ state: "detached" });
}

export async function edited(page: Page): Promise<void> {
  await say(page, "edit yes");
  await untilIdle(page, "The list no longer jumps after a resize.");
  await rowOf(page, "Edit src/list/scroll.rs").click();
  await page.locator("[data-line]").first().waitFor();
}

export async function citeLine(page: Page, words: string, text = ""): Promise<void> {
  const line = page.locator("[data-line]", { hasText: words }).first();

  await line.click({ clickCount: 3, position: { x: 60, y: 8 } });
  await page.keyboard.press("ControlOrMeta+k");
  await comment(page, text);
}

export async function thought(page: Page): Promise<void> {
  await say(page, "think");
  await untilIdle(page, "I clear both in the same place");
}

export async function is<Told>(
  what: string,
  look: () => Told | Promise<Told>,
  wanted: Told,
): Promise<string[]> {
  const end = Date.now() + LONGEST_MS;
  let faults = same(what, await look(), wanted);

  while (faults.length > 0 && Date.now() < end) {
    await Bun.sleep(LOOK_AGAIN_MS);
    faults = same(what, await look(), wanted);
  }

  return faults;
}

export function controlOf(page: Page): Promise<string | null> {
  return page.getByRole("button", { name: /^Options: / }).getAttribute("aria-label");
}

export function shows(page: Page, words: string | RegExp): () => Promise<boolean> {
  return () => page.locator('[data-testid="conversation"]').getByText(words).last().isVisible();
}
