import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { type Case, playAll } from "../support/cases";

const FIRST = "Edit src/list/scroll.rs";
const SECOND = "git log --oneline";
const A_WHILE_MS = 1000;
const BETWEEN_CLICKS_MS = [0, 60, 200];

async function answers(page: Page, between: number): Promise<string[]> {
  await say(page, "permissions");
  await page.getByText("Request 1 of 2").waitFor();
  await page.waitForTimeout(A_WHILE_MS);

  const yes = page.getByRole("button", { name: "Yes", exact: true });
  const box = await yes.boundingBox();

  if (!box) {
    return ["there is no Yes"];
  }

  await page.mouse.dblclick(box.x + box.width / 2, box.y + box.height / 2, { delay: between });
  await page.getByText("Request 1 of 2").waitFor({ state: "hidden" });
  await page.waitForTimeout(A_WHILE_MS);

  const isOpen = await yes.isVisible();
  const isOver = await page.getByText("Thank you, both are answered.").isVisible();

  if (!isOpen || isOver) {
    return [`a double click on ${FIRST} also answered ${SECOND}`];
  }

  await yes.click();
  await page.getByText("Thank you, both are answered.").waitFor();

  return [];
}

async function hurries(page: Page): Promise<string[]> {
  await say(page, "permissions");
  await page.getByText("Request 1 of 2").waitFor();
  await page.waitForTimeout(A_WHILE_MS);

  const yes = page.getByRole("button", { name: "Yes", exact: true });
  const box = await yes.boundingBox();
  const at = { x: (box?.x ?? 0) + 5, y: (box?.y ?? 0) + 5 };

  await page.mouse.click(at.x, at.y);
  await page.getByText("Request 1 of 2").waitFor({ state: "hidden" });
  await page.mouse.click(at.x, at.y);
  await page.waitForTimeout(A_WHILE_MS);

  return (await yes.isVisible()) ? [] : ["a click just after the first also answered the second"];
}

export function check(browser: Browser): Promise<string[]> {
  const doubles: Case[] = BETWEEN_CLICKS_MS.map((between) => ({
    name: `a double click on Yes, ${between} ms`,
    play: (page) => answers(page, between),
  }));

  return playAll(browser, [...doubles, { name: "a click right after Yes", play: hurries }]);
}
