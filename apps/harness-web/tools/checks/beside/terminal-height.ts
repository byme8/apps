import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { settle } from "../support/acting";
import { playAll } from "../support/cases";
import { enter, openShell, panelOf, untilShown } from "../support/terminal/shell";
import { answeredThreads, messageOf, newThread, same } from "../support/threads";

async function heightOf(page: Page): Promise<number> {
  return Math.round((await panelOf(page).boundingBox())?.height ?? 0);
}

async function drag(page: Page, by: number): Promise<void> {
  const { x = 0, y = 0 } = (await panelOf(page).boundingBox()) ?? {};

  await page.mouse.move(x + 200, y);
  await page.mouse.down();
  await page.mouse.move(x + 200, y + by, { steps: 5 });
  await page.mouse.up();
}

async function rowsIn(page: Page, when: string): Promise<number> {
  await enter(page, `clear; echo ${when} $(stty size)`);

  const shown = await untilShown(page, new RegExp(`(^|\\n)${when} \\d+ \\d+\\n`));

  return Number(new RegExp(`${when} (\\d+)`).exec(shown)?.[1]);
}

function bottomOf(box: { y: number; height: number } | null): number {
  return (box?.y ?? 0) + (box?.height ?? 0);
}

async function staysWithin(page: Page, usual: number): Promise<string[]> {
  await drag(page, 900);
  await settle(page);

  const least = await heightOf(page);

  await drag(page, -900);
  await settle(page);

  const highest = await heightOf(page);
  const box = await messageOf(page).boundingBox();

  const isAbove = (box?.y ?? 0) > 0 && bottomOf(box) <= 800 - highest;

  return [
    ...same("the least height", least, 120),
    ...same("the highest is higher", highest > usual, true),
    ...same("the message field is above it", isAbove, true),
  ];
}

async function isDragged(page: Page): Promise<string[]> {
  await answeredThreads(page, ["One"]);
  await openShell(page);

  const first = await heightOf(page);
  const firstRows = await rowsIn(page, "before");

  await drag(page, -90);
  await settle(page);

  const taller = await heightOf(page);
  const tallerRows = await rowsIn(page, "after");

  await newThread(page);
  await openShell(page);

  const other = await heightOf(page);

  return [
    ...same("the drag", taller - first, 90),
    ...same("the rows the shell gained", tallerRows - firstRows, 5),
    ...same("the height in another thread", other, taller),
    ...(await staysWithin(page, taller)),
  ];
}

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, [{ name: "the height", play: isDragged }]);
}
