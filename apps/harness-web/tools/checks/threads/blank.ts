import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { Change } from "../../../web/src/link/types";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { standBetween, withChanges } from "../support/between";
import { type Case, playAll } from "../support/cases";
import { same, untilOpen } from "../support/threads";

const LOOKS = 5;
const TURNS = '[role="progressbar"], [role="status"], [aria-busy="true"], .animate-spin';

function moving(): string[] {
  const inView = document.querySelector("main");

  return document
    .getAnimations()
    .filter(({ playState }) => playState === "running")
    .map(({ effect }) => (effect instanceof KeyframeEffect ? effect.target : null))
    .filter((target): target is Element => target !== null && inView?.contains(target) === true)
    .map(({ outerHTML }) => outerHTML.slice(0, 80));
}

function unread(change: Change): Change {
  if (change.kind === "standing") {
    return { ...change, standing: { ...change.standing, phase: "loading" } };
  }

  return change.kind === "picture" ? { ...change, entries: [] } : change;
}

async function whileRead(page: Page): Promise<string[]> {
  const place = page.getByTestId("conversation");

  await say(page, "Done\nunknown");
  await untilIdle(page, "I am a fake agent");
  await standBetween(page, (batch) => withChanges(batch, unread));
  await untilOpen(page, "Done");
  await settle(page);

  const seen: string[] = [];

  for (let look = 0; look < LOOKS; look += 1) {
    seen.push(...(await page.evaluate(moving)));
    await page.waitForTimeout(100);
  }

  return [
    ...same("the words", (await place.innerText()).trim(), ""),
    ...same("what moves", seen, []),
    ...same("the signs of waiting", await place.locator(TURNS).count(), 0),
    ...same("the pictures and signs", await place.locator("svg, img").count(), 0),
  ];
}

const CASES: Case[] = [{ name: "a conversation that is still read", play: whileRead }];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
