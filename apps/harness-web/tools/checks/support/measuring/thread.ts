import type { Page } from "../../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../app";
import { rowOf, settle } from "../acting";
import { newThread, openThread, threadRow } from "../threads";
import { type Line, type Marks, median, watchFrames, watchKeys } from "./marks";

type Timed = Window & { drawn: number | undefined; pressed: number };

const END = "That was the whole history with its tools.";
const SWITCHES = 7;
const SWITCH_LIMIT_MS = 150;
const KEY_LIMIT_MS = 50;
const FRAME_LIMIT_MS = 50;
const KEYS = 60;
const BETWEEN_KEYS_MS = 80;
const SCROLL_MS = 10_000;
const LONG_THREAD = "Long";
const SHORT_THREAD = "Short";

export async function fill(page: Page): Promise<void> {
  await say(page, `${LONG_THREAD}\nhistory-tools`);
  await untilIdle(page, END);
}

async function openDiffs(page: Page): Promise<number> {
  let opened = 0;

  for (const part of [199, 198, 98]) {
    const row = rowOf(page, `Edit src/part_${part}.rs`);

    await page.mouse.move(650, 300);

    for (let step = 0; step < 400 && (await row.count()) === 0; step += 1) {
      await page.mouse.wheel(0, -900);
      await page.waitForTimeout(20);
    }

    if ((await row.count()) > 0) {
      await row.click();
      await settle(page);
      opened += 1;
    }
  }

  return opened;
}

function frameLine(what: string, frames: number[], isWhole = true): Line {
  const worst = Math.max(...frames);
  const late = frames.filter((frame) => frame > FRAME_LIMIT_MS).length;
  const middle = Math.round(median(frames));

  return {
    what,
    limit: "no frame over 50 ms",
    found: `longest ${Math.round(worst)} ms, middle ${middle}, ${late} of ${frames.length} over 50`,
    isMet: isWhole && worst <= FRAME_LIMIT_MS,
  };
}

function gaps(page: Page): Promise<number[]> {
  return page.evaluate(() => (window as unknown as Marks).gaps);
}

export async function scrolling(page: Page): Promise<Line[]> {
  const opened = await openDiffs(page);

  await page.evaluate(watchFrames);

  const end = Date.now() + SCROLL_MS;

  for (let step = 0; Date.now() < end; step += 1) {
    await page.mouse.wheel(0, step % 100 < 50 ? 240 : -240);
    await page.waitForTimeout(16);
  }

  return [frameLine(`10 s of scrolling with ${opened} diffs open`, await gaps(page), opened === 3)];
}

export async function growing(page: Page): Promise<Line[]> {
  await say(page, "long real");
  await page.getByText("Reply 2", { exact: true }).waitFor();
  await page.evaluate(watchKeys);
  await page.evaluate(watchFrames);
  await page.getByRole("textbox", { name: "Message" }).focus();
  await page.keyboard.type("x".repeat(KEYS), { delay: BETWEEN_KEYS_MS });
  await settle(page);

  const isStreaming = await page.getByRole("button", { name: "Stop", exact: true }).isVisible();
  const keys = await page.evaluate(() => (window as unknown as Marks).keys);
  const typed = await page.getByRole("textbox", { name: "Message" }).inputValue();
  const frames = await gaps(page);
  const worst = Math.max(...keys);

  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await page.getByRole("textbox", { name: "Message" }).fill("");

  if (!isStreaming || typed.length !== KEYS) {
    throw new Error(`the keys were not measured while streaming: ${typed.length} letters`);
  }

  return [
    {
      what: "a key is on screen while an answer streams under 2,002 entries",
      limit: `${KEY_LIMIT_MS} ms`,
      found: `${Math.round(worst)} ms at worst, ${Math.round(median(keys))} ms in the middle`,
      isMet: worst <= KEY_LIMIT_MS,
    },
    frameLine("a reply that grows under 2,002 entries", frames),
  ];
}

function watchSwitch(): void {
  const seen = window as unknown as Timed;

  seen.drawn = undefined;

  document.addEventListener("click", () => (seen.pressed = performance.now()), {
    capture: true,
    once: true,
  });

  const look = (): void => {
    const last = document.querySelector('[data-testid="conversation"]')?.textContent ?? "";

    if (/Reply \d+|the whole history/.test(last)) {
      requestAnimationFrame(() => {
        setTimeout(() => (seen.drawn ??= performance.now() - seen.pressed));
      });
    } else {
      requestAnimationFrame(look);
    }
  };

  requestAnimationFrame(look);
}

export async function switching(page: Page): Promise<Line[]> {
  const times: number[] = [];

  await newThread(page);
  await say(page, `${SHORT_THREAD}\nunknown`);
  await untilIdle(page, "I am a fake agent");
  await settle(page);

  for (let time = 0; time < SWITCHES; time += 1) {
    await page.evaluate(watchSwitch);
    await threadRow(page, LONG_THREAD).click();
    await page.waitForFunction(() => (window as unknown as Timed).drawn !== undefined);
    times.push(await page.evaluate(() => (window as unknown as Timed).drawn ?? 0));
    await openThread(page, SHORT_THREAD);
    await settle(page);
  }

  await openThread(page, LONG_THREAD);
  await settle(page);

  const all = times.map((time) => Math.round(time)).join(", ");
  const middle = Math.round(median(times));

  return [
    {
      what: "a switch to 2,002 entries, from the click to the text",
      limit: `${SWITCH_LIMIT_MS} ms, that of opening`,
      found: `${middle} ms in the middle (${all})`,
      isMet: middle <= SWITCH_LIMIT_MS,
    },
  ];
}
