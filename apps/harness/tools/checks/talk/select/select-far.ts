import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../app";
import { clipboardOf, emptyClipboard, settle } from "../../support/acting";
import { type Case, playAll } from "../../support/cases";
import { same, until } from "../../support/threads";

type Spot = { reply: number; x: number; y: number };

const REPLIES = 200;
const MIDDLE = 300;
const FAR = 4_000;
const COPY = "ControlOrMeta+c";

async function start(page: Page): Promise<void> {
  await say(page, "long fast");
  await untilIdle(page, `Reply ${REPLIES}`);
  await settle(page);
}

async function inView(page: Page): Promise<Spot[]> {
  const spots = await page.locator("[data-reply]").evaluateAll((all) => {
    return all.map((reply) => {
      const { x, y } = reply.getBoundingClientRect();
      const [, number] = /Reply (\d+)/.exec(reply.textContent) ?? [];

      return { reply: Number(number), x: x + 6, y: y + 10 };
    });
  });

  const height = page.viewportSize()?.height ?? 0;

  return spots
    .filter(({ y }) => y > MIDDLE / 2 && y < height - MIDDLE / 2)
    .sort((one, other) => one.y - other.y);
}

async function spotAt(page: Page, at: number): Promise<Spot> {
  const spot = (await inView(page)).at(at);

  if (!spot) {
    throw new Error("no reply is in view");
  }

  return spot;
}

async function wheel(page: Page, by: number, times: number): Promise<void> {
  for (let gone = 0; gone < times; gone += 1) {
    await page.mouse.wheel(0, by);
    await page.waitForTimeout(40);
  }
}

async function selectedEnds(page: Page): Promise<number[]> {
  const ends = await page.evaluate(() => {
    const selection = getSelection();

    return [selection?.anchorNode, selection?.focusNode].map((node) => {
      const entry = node?.parentElement?.closest("[data-entry]");

      return /Reply (\d+)/.exec(entry?.textContent ?? "")?.[1];
    });
  });

  return ends.map(Number).sort((one, other) => one - other);
}

async function copiedReplies(page: Page): Promise<number[]> {
  await emptyClipboard(page);

  const empty = await clipboardOf(page);

  await page.keyboard.press(COPY);
  await until(async () => (await clipboardOf(page)) !== empty, "a copy");

  return [...(await clipboardOf(page)).matchAll(/Reply (\d+)/g)].map((found) => Number(found[1]));
}

async function gaps(page: Page, least: number): Promise<string[]> {
  const [from = 0, to = 0] = await selectedEnds(page);
  const copied = await copiedReplies(page);
  const isEach = copied.every((reply, at) => at === 0 || reply === (copied[at - 1] ?? 0) + 1);

  return [
    ...same("each reply once and in order", isEach, true),
    ...same("the first", (copied[0] ?? 0) - from <= 1, true),
    ...same("the last", to - (copied.at(-1) ?? 0) <= 1, true),
    ...same(`${copied.length} replies are enough`, copied.length > least, true),
  ];
}

async function dragged(page: Page, by: number, times: number): Promise<void> {
  const { x, y } = await spotAt(page, -1);

  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + 9, y - 9);

  for (let gone = 0; gone < times; gone += 1) {
    await wheel(page, by, 1);
    await page.mouse.move(x + (gone % 2), MIDDLE);
  }

  await page.mouse.up();
}

async function byDrag(page: Page): Promise<string[]> {
  await start(page);
  await dragged(page, -250, 40);

  const atTop = await gaps(page, 100);

  await wheel(page, FAR, 12);

  return [...atTop, ...(await gaps(page, 100)).map((fault) => `scrolled back: ${fault}`)];
}

async function byShift(page: Page): Promise<string[]> {
  await start(page);

  const last = await spotAt(page, -1);

  await page.mouse.click(last.x, last.y);
  await page.mouse.move(last.x, MIDDLE);
  await wheel(page, -FAR, 12);

  const first = await spotAt(page, 0);

  await page.keyboard.down("Shift");
  await page.mouse.click(first.x, first.y);
  await page.keyboard.up("Shift");

  return gaps(page, REPLIES - 20);
}

async function allOfOne(page: Page): Promise<string[]> {
  await start(page);

  const { reply, x, y } = await spotAt(page, 0);

  await page.mouse.click(x, y);
  await page.mouse.move(x, MIDDLE);
  await wheel(page, -FAR, 12);
  await page.keyboard.press("ControlOrMeta+a");

  return same("the pressed reply", String(await copiedReplies(page)), String(reply));
}

const CASES: Case[] = [
  { name: "a drag over replies that scroll away", play: byDrag },
  { name: "Shift+click far away, copied at once", play: byShift },
  { name: "Cmd+A for a reply that scrolled away", play: allOfOne },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 1);
}
