import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { newThread, openThread, threadRow, withPage } from "../support/threads";

type Timed = Window & { drawn: number | undefined; pressed: number };

const END = "That was the whole history with its tools.";
const TIMES = 5;
const LIMIT_MS = 250;
const LONG_WAIT_MS = 120_000;

function watch(): void {
  const seen = window as unknown as Timed;

  seen.drawn = undefined;

  document.addEventListener("click", () => (seen.pressed = performance.now()), {
    capture: true,
    once: true,
  });

  const look = (): void => {
    const last = document.querySelector('[data-testid="conversation"]')?.textContent ?? "";

    if (last.includes("That was the whole history")) {
      requestAnimationFrame(() => {
        setTimeout(() => (seen.drawn ??= performance.now() - seen.pressed));
      });
    } else {
      requestAnimationFrame(look);
    }
  };

  requestAnimationFrame(look);
}

async function timed(page: Page): Promise<string[]> {
  page.setDefaultTimeout(LONG_WAIT_MS);
  await say(page, "Long\nhistory-tools");
  await untilIdle(page, END);
  await newThread(page);
  await say(page, "Short\nunknown");
  await untilIdle(page, "I am a fake agent");
  await settle(page);

  const times: number[] = [];

  for (let time = 0; time < TIMES; time += 1) {
    await page.evaluate(watch);
    await threadRow(page, "Long").click();
    await page.waitForFunction(() => (window as unknown as Timed).drawn !== undefined);
    times.push(await page.evaluate(() => (window as unknown as Timed).drawn ?? 0));
    await openThread(page, "Short");
    await settle(page);
  }

  const middle = [...times].sort((one, other) => one - other)[Math.floor(TIMES / 2)] ?? 0;
  const all = times.map((time) => Math.round(time)).join(", ");

  console.log(`shown  2,002 entries by a click in the sidebar: ${Math.round(middle)} ms (${all})`);

  return middle > LIMIT_MS ? [`2,002 entries take ${Math.round(middle)} ms to open`] : [];
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return withPage(browser, {}, timed);
}
