import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { panelOf, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { namesOf } from "../support/words/reading";

const SMALLEST = { width: 480, height: 360 };

function hiddenWhy(element: Element): string {
  const { left, top, right, bottom } = element.getBoundingClientRect();
  const isInside = left >= 0 && top >= 0 && right <= innerWidth && bottom <= innerHeight;

  if (!isInside) {
    return `lies at ${[left, top, right, bottom].map(Math.round).join(", ")}`;
  }

  const hit = document.elementFromPoint((left + right) / 2, (top + bottom) / 2);

  return hit && (element.contains(hit) || hit.contains(element)) ? "" : "is covered";
}

async function outOfReach(buttons: Locator): Promise<string[]> {
  const faults: string[] = [];

  for (const button of await buttons.all()) {
    if (await button.evaluate((element) => element.getRootNode() !== document)) {
      continue;
    }

    const why = await button.evaluate(hiddenWhy);
    const { name } = await namesOf(button);

    faults.push(...(why === "" ? [] : [`"${name}" ${why}`]));
  }

  return faults;
}

function scrolls(panel: Element): boolean {
  const body = [panel, ...panel.querySelectorAll("*")].find((part) => {
    const { overflowY } = getComputedStyle(part);

    return /auto|scroll/.test(overflowY) && part.scrollHeight > part.clientHeight + 1;
  });

  body?.scrollBy(0, body.scrollHeight);

  return body !== undefined && body.scrollTop > 0 && body.clientHeight > 0;
}

async function fits(page: Page, message: string, last: string): Promise<string[]> {
  await say(page, message);

  const panel = panelOf(page);

  await panel.waitFor();
  await settle(page);

  const buttons = panel.getByRole("button");
  const below = page.getByRole("button", { name: /^(Stop|Submit|Next question)$/ });
  const field = page.locator("main").getByRole("textbox");
  const faults = await outOfReach(buttons);
  const around = [...(await outOfReach(below)), ...(await outOfReach(field))];
  const doesScroll = await panel.evaluate(scrolls);

  if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)) {
    faults.push("the window scrolls sideways");
  }

  await page.getByRole("button", { name: last, exact: true }).click();
  await settle(page);

  return [...faults, ...around, ...(doesScroll ? [] : ["the body does not scroll"])];
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    { name: "edit", play: (page) => fits(page, "edit", "Yes") },
    { name: "permissions", play: (page) => fits(page, "permissions", "Next request") },
    { name: "questions", play: (page) => fits(page, "questions", "Decline") },
  ];

  return playAll(
    browser,
    cases.map((one) => ({ ...one, look: SMALLEST })),
  );
}
