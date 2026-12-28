import { type Browser, type Page, webkit } from "../../web/node_modules/@playwright/test";
import { type App, inApp, openPage } from "./app";
import { type Line, type Marks, median, table, watchOpening } from "./support/measuring/marks";
import { fill, growing, scrolling, switching } from "./support/measuring/thread";
import { memoryInTheWindow } from "./support/measuring/webview";

const ENTRIES = 2_002;
const OPENINGS = 10;
const OPEN_LIMIT_MS = 150;
const LONG_WAIT_MS = 120_000;
const PARTS = ["connected", "received", "parsed", "applied", "drawn"];
const LATE_MEASURE = "ResizeObserver loop completed with undelivered notifications";

async function opening(browser: Browser, app: App): Promise<Line[]> {
  const all: Record<string, number>[] = [];

  for (let time = 0; time < OPENINGS; time += 1) {
    const { page, close } = await openPage(browser, app, { before: watchOpening });

    await page.waitForFunction(() => "drawn" in (window as unknown as Marks).marks);
    all.push(await page.evaluate(() => (window as unknown as Marks).marks));
    await close();
  }

  const middle = PARTS.map((part) => Math.round(median(all.map((marks) => marks[part] ?? 0))));
  const parts = PARTS.map((part, at) => `${part} ${middle[at]}`).join(", ");
  const drawn = middle.at(-1) ?? 0;

  return [
    {
      what: `${ENTRIES} entries open, from the start of the load to the first text`,
      limit: `${OPEN_LIMIT_MS} ms`,
      found: `${drawn} ms, the middle of ${OPENINGS} (${parts})`,
      isMet: drawn > 0 && drawn <= OPEN_LIMIT_MS,
    },
  ];
}

type Told = { lines: Line[]; faults: string[] };

async function inOwnBrowser(app: App, play: (page: Page) => Promise<Line[]>): Promise<Told> {
  const own = await webkit.launch();

  try {
    const { page, faults, close } = await openPage(own, app);

    page.setDefaultTimeout(LONG_WAIT_MS);

    const lines = await play(page);

    await close();

    return { lines, faults: faults.filter((fault) => !fault.includes(LATE_MEASURE)) };
  } finally {
    await own.close();
  }
}

async function readThrough(page: Page): Promise<Line[]> {
  await fill(page);

  return scrolling(page);
}

async function workedIn(page: Page): Promise<Line[]> {
  return [...(await growing(page)), ...(await switching(page))];
}

export const engines = [webkit];

export async function check(browser: Browser): Promise<string[]> {
  const memory = await memoryInTheWindow();

  return inApp({}, async (app) => {
    const read = await inOwnBrowser(app, readThrough);
    const opened = await opening(browser, app);
    const worked = await inOwnBrowser(app, workedIn);

    table([...opened, ...read.lines, ...worked.lines, ...memory]);

    return [...read.faults, ...worked.faults];
  });
}
