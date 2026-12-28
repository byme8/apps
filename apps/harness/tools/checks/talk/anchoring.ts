import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { isInView, replyOf, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";

const LAST_OF_LONG = "Reply 200";
const THOUGHT = "I clear both in the same place";
const HIGHEST = 16;
const LOWEST = 40;
const WORKING = "Fake agent is working";

function fromTop(message: Locator): Promise<number> {
  return message.evaluate((element) => {
    const view = document.querySelector('[data-testid="conversation"]')?.getBoundingClientRect();

    return Math.round(element.getBoundingClientRect().top - (view?.top ?? 0));
  });
}

async function atTop(page: Page, when: string, text: string): Promise<string[]> {
  const message = page.locator('[data-kind="text"] .bg-secondary').filter({ hasText: text }).last();
  const top = await fromTop(message);

  return top >= HIGHEST && top <= LOWEST ? [] : [`${when}, the message is ${top} px from the top`];
}

async function longFirst(page: Page): Promise<void> {
  await say(page, "long fast");
  await untilIdle(page, LAST_OF_LONG);
}

async function sending(page: Page): Promise<string[]> {
  await longFirst(page);
  await say(page, "think");

  const line = page.getByRole("status").filter({ hasText: WORKING });

  await line.waitFor();
  await settle(page);

  const isShown = await isInView(line);
  const early = await atTop(page, "at work", "think");

  await untilIdle(page, THOUGHT);
  await settle(page);

  return [
    ...early,
    ...(isShown ? [] : ["the line that says it works is not in view"]),
    ...(await atTop(page, "at the end", "think")),
    ...((await isInView(replyOf(page, THOUGHT))) ? [] : ["the reply is not in view"]),
    ...((await line.count()) === 0 ? [] : ["it still says it works"]),
  ];
}

async function first(page: Page): Promise<string[]> {
  await say(page, "think");
  await page.getByRole("status").filter({ hasText: WORKING }).waitFor();
  await settle(page);

  return atTop(page, "the first one", "think");
}

async function outgrown(page: Page): Promise<string[]> {
  await longFirst(page);
  await settle(page);

  const isFollowed = await isInView(replyOf(page, LAST_OF_LONG));

  return isFollowed ? [] : ["the end of a long reply is not followed"];
}

const CASES: Case[] = [
  { name: "a message after a long one", start: { speed: "real" }, play: sending },
  { name: "the first message", start: { speed: "real" }, play: first },
  { name: "a reply longer than the view", play: outgrown },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
