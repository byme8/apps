import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { type Case, playAll } from "../support/cases";

const TIMES = 4;
const UP = -600;
const LEAST_LEFT = 200;
const LATER_MS = 900;

async function leftBelow(page: Page): Promise<number> {
  return page.evaluate(() => {
    const all = [...document.querySelectorAll<HTMLElement>('[data-testid="conversation"] *')];

    const scrolls = (one: HTMLElement): boolean =>
      /auto|scroll/.test(getComputedStyle(one).overflowY);

    const view = all.find((one) => scrolls(one) && one.scrollHeight > one.clientHeight + 100);

    return view ? view.scrollHeight - view.clientHeight - view.scrollTop : 0;
  });
}

async function staysRaised(page: Page): Promise<string[]> {
  await say(page, "long");
  await page.mouse.move(650, 200);
  await page.getByText("Reply 20", { exact: false }).first().waitFor();
  await page.mouse.wheel(0, UP);
  await page.waitForTimeout(LATER_MS);

  const left = await leftBelow(page);

  return left > LEAST_LEFT ? [] : [`the view is ${Math.round(left)} px above the end`];
}

const CASES: Case[] = Array.from({ length: TIMES }, (_, at) => ({
  name: `scrolled up as an entry arrives, time ${at + 1}`,
  start: { speed: "real" },
  play: staysRaised,
}));

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 2);
}
