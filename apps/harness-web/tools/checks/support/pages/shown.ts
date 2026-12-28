import { writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Locator, Page } from "../../../../web/node_modules/@playwright/test";
import { type App, say } from "../../app";
import { settle } from "../acting";

const FILE = "no-such-page.html";
const LONGEST_MS = 10_000;
const LOOK_AGAIN_MS = 20;

export function writePage({ room }: Pick<App, "room">, html: string): void {
  writeFileSync(join(room.folder, FILE), html);
}

export function framesIn(page: Page, place: "conversation" | "large"): Locator {
  const large = page.locator("section", { has: page.locator("[data-back]") });

  return (place === "large" ? large : page.getByTestId("conversation")).locator("iframe");
}

async function addressOf(frame: Locator): Promise<string> {
  await frame.waitFor();

  return (await frame.getAttribute("src"))?.split("#", 1)[0] ?? "";
}

export async function showPage(page: Page, app: App, html: string): Promise<string> {
  writePage(app, html);
  await say(page, "page-broken");

  return addressOf(framesIn(page, "conversation").last());
}

function isAsHighAsContent(body: Element): boolean {
  const bottom = body.getBoundingClientRect().bottom + scrollY;
  const root = document.documentElement;
  const height = Math.ceil(Math.max(body.scrollHeight, bottom, root.offsetHeight));

  return innerHeight === height && root.scrollHeight === height;
}

export async function untilAsHighAsContent(page: Page): Promise<void> {
  const body = framesIn(page, "conversation").last().contentFrame().locator("body");
  const end = performance.now() + LONGEST_MS;

  while (!(await body.evaluate(isAsHighAsContent))) {
    if (performance.now() > end) {
      throw new Error("The page never got the height of its content.");
    }

    await page.waitForTimeout(LOOK_AGAIN_MS);
  }

  await settle(page);
}

export async function openLarge(page: Page): Promise<string> {
  await page.getByRole("button", { name: "Open large" }).last().click();

  return addressOf(framesIn(page, "large").first());
}
