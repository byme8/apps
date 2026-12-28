import { type Browser, type Page, webkit } from "../../web/node_modules/@playwright/test";
import { type Shown, startStub } from "./stub";

type Case = { name: string; pages: number[]; step: number };
type Watched = Window & { faults: string[] };

const ROWS = 60;
const ROUNDS = 2;
const LONGEST_WAY = 12_000;
const BETWEEN_STEPS_MS = 30;
const SETTLE_MS = 800;
const ADDED_ROWS = 25;
const CLOSED = "tried to open another page";
const VIEW = { viewport: { width: 1000, height: 800 } };

const SINGLE = [31, 41, 46, 51, 56, 59, 60];
const STEPS = [120, 300, 900];

const CASES: Case[] = [
  ...SINGLE.flatMap((page) =>
    STEPS.map((step) => ({ name: `page at ${page}, ${step} px`, pages: [page], step })),
  ),
  ...STEPS.map((step) => ({ name: `seven pages, ${step} px`, pages: SINGLE, step })),
];

function watchLoads(): void {
  const watched = window as unknown as Watched;
  const loads = new WeakMap<EventTarget, number>();

  watched.faults = [];

  document.addEventListener(
    "load",
    ({ target }) => {
      if (target instanceof HTMLIFrameElement) {
        const count = (loads.get(target) ?? 0) + 1;

        loads.set(target, count);

        if (count > 1) {
          watched.faults.push("a page was loaded again");
        }
      }
    },
    true,
  );
}

function watchView(): void {
  let near = new Map<string, Element>();

  const look = (): void => {
    const now = new Map<string, Element>();

    for (const frame of document.querySelectorAll("iframe")) {
      const { top, bottom } = frame.getBoundingClientRect();
      const entry = frame.closest<HTMLElement>("[data-entry]")?.dataset.entry ?? "";

      if (near.has(entry) && near.get(entry) !== frame) {
        (window as unknown as Watched).faults.push("a page in view was drawn anew");
      }

      if (bottom > 0 && top < window.innerHeight) {
        now.set(entry, frame);
      }
    }

    near = now;
    requestAnimationFrame(look);
  };

  requestAnimationFrame(look);
}

async function faultsOf(page: Page): Promise<string[]> {
  const faults = await page.evaluate(() => {
    const rows = [...document.querySelectorAll<HTMLElement>("[data-entry]")];
    const keys = rows.map(({ dataset }) => Number(dataset.entry));
    const isSorted = keys.every((key, at) => at === 0 || key > (keys[at - 1] ?? 0));
    const { faults: seen } = window as unknown as Watched;

    return isSorted ? seen : [...seen, `the rows stand in the order ${keys.join(" ")}`];
  });

  const isClosed = (await page.getByText(CLOSED).count()) > 0;

  return [...new Set(isClosed ? [...faults, "a page was closed"] : faults)];
}

async function scroll(page: Page, step: number): Promise<void> {
  await page.mouse.move(500, 300);

  for (let round = 0; round < ROUNDS; round += 1) {
    for (const way of [-step, step]) {
      for (let gone = 0; gone < LONGEST_WAY; gone += step) {
        await page.mouse.wheel(0, way);
        await page.waitForTimeout(BETWEEN_STEPS_MS);
      }
    }
  }
}

async function opened(browser: Browser, shown: Shown) {
  const stub = await startStub(shown);
  const page = await browser.newPage(VIEW);

  await page.addInitScript(watchLoads);
  await page.addInitScript(watchView);
  await page.goto(stub.address);
  await page.locator("[data-entry]").first().waitFor();
  await page.waitForTimeout(SETTLE_MS);

  return {
    page,
    stub,
    close: async () => {
      await page.close();
      await stub.stop();
    },
  };
}

async function scrolled(browser: Browser, { pages, step }: Case): Promise<string[]> {
  const { page, close } = await opened(browser, { rows: ROWS, pages, page: "still" });

  await scroll(page, step);
  await page.waitForTimeout(SETTLE_MS);

  const faults = await faultsOf(page);

  await close();

  return faults;
}

async function growing(browser: Browser): Promise<string[]> {
  const shown: Shown = { rows: ROWS, pages: [ROWS, ROWS + 3], page: "still" };
  const { page, stub, close } = await opened(browser, shown);

  for (let row = 0; row < ADDED_ROWS; row += 1) {
    stub.addRow();
    await page.waitForTimeout(BETWEEN_STEPS_MS * 2);
  }

  await page.waitForTimeout(SETTLE_MS);

  const faults = await faultsOf(page);
  const isAtEnd = await page.locator(`[data-entry="${ROWS + ADDED_ROWS}"]`).isVisible();

  await close();

  return isAtEnd ? faults : [...faults, "the end was not followed"];
}

async function leaving(browser: Browser): Promise<string[]> {
  const { page, close } = await opened(browser, { rows: ROWS, pages: [ROWS], page: "leaves" });

  await page.waitForTimeout(SETTLE_MS);

  const isClosed = (await page.getByText(CLOSED).count()) > 0;

  await close();

  return isClosed ? [] : ["a page that led its frame away was not closed"];
}

export const engines = [webkit];

export async function check(browser: Browser): Promise<string[]> {
  const failures: string[] = [];

  const note = (name: string, faults: string[]) =>
    failures.push(...faults.map((fault) => `${name}: ${fault}`));

  await Promise.all([
    ...CASES.map(async (one) => note(one.name, await scrolled(browser, one))),
    growing(browser).then((faults) => note("rows added at the end", faults)),
    leaving(browser).then((faults) => note("a page that leaves", faults)),
  ]);

  return failures;
}
