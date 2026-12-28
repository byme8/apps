import type { Browser, Locator, Page } from "../../../../web/node_modules/@playwright/test";
import type { Change } from "../../../../web/src/link/types";
import { type Look, openPage } from "../../app";
import { type Core, startCore } from "./core";
import type { State, Thread } from "./listed";

export type Played = {
  name: string;
  state: State;
  more?: Change[];
  look?: Look;
  answers?: Parameters<typeof startCore>[2];
  play: (page: Page, core: Core) => Promise<string[]>;
};

export const SMALLEST = { width: 480, height: 360 };

export const ROWS = [
  "1 Release | 2 Plan | 3 Notes | 4 Prices",
  "1 Checkout | 2 Basket",
  "1 list | 2 Icons",
  "1 shop | 2 Fonts",
].join(" | ");

const STEPS = 6;
const TURN_MS = 60;
const MOST_KEYS = 80;

type Given = Partial<Thread> & Pick<Thread, "id" | "title">;

function thread(given: Given): Thread {
  const place = { parent: null, group: null, folder: "/list" };

  return { ...place, mark: "none", isFolded: false, isSettled: false, ...given };
}

export function stateOf(given: Given[], more: Partial<State> = {}): State {
  const quiet = { closed: [], open: 1, search: "", isSettled: false, dialog: null };

  return { groups: [], folders: ["/list"], ...quiet, threads: given.map(thread), ...more };
}

export function twoGroups(): State {
  const groups = [
    { id: 1, name: "Release", notes: "" },
    { id: 2, name: "Checkout", notes: "" },
  ];

  const threads = [
    { id: 1, title: "Plan", group: 1 },
    { id: 2, title: "Notes", group: 1, parent: 1 },
    { id: 3, title: "Prices", group: 1, parent: 2 },
    { id: 4, title: "Basket", group: 2 },
    { id: 5, title: "Icons" },
    { id: 6, title: "Fonts", folder: "/shop" },
  ];

  return stateOf(threads, { groups, folders: ["/list", "/shop"] });
}

export function turn(page: Page): Promise<void> {
  return page.waitForTimeout(TURN_MS);
}

export function rowNamed(page: Page, title: string): Locator {
  return page.getByRole("treeitem", { name: new RegExp(`^${title}(,|$)`) });
}

export async function rowsIn(page: Page): Promise<string> {
  await turn(page);

  const rows = await page.getByRole("treeitem").evaluateAll((all) =>
    all.map((row) => {
      const [title = ""] = (row.getAttribute("aria-label") ?? "").split(",");

      return `${row.getAttribute("aria-level")} ${title}`;
    }),
  );

  return rows.join(" | ");
}

export function differs(what: string, found: unknown, wanted: unknown): string[] {
  const one = JSON.stringify(found);
  const other = JSON.stringify(wanted);

  return one === other ? [] : [`${what}: ${one} instead of ${other}`];
}

async function middleOf(row: Locator): Promise<{ x: number; y: number }> {
  await row.scrollIntoViewIfNeeded();

  const box = await row.boundingBox();

  if (!box) {
    throw new Error("the row is not drawn");
  }

  return { x: box.x + box.width / 3, y: box.y + box.height / 2 };
}

export async function dragOver(page: Page, from: Locator, to: Locator): Promise<void> {
  const start = await middleOf(from);

  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x + 8, start.y + 2);

  const end = await middleOf(to);

  await page.mouse.move(end.x, end.y, { steps: STEPS });
  await turn(page);
}

export async function drag(page: Page, from: string, to: string): Promise<void> {
  await dragOver(page, rowNamed(page, from), rowNamed(page, to));
  await page.mouse.up();
  await turn(page);
}

export function focusedName(page: Page): Promise<string> {
  return page.evaluate(() => {
    const { activeElement: at } = document;

    return at?.getAttribute("aria-label") ?? at?.textContent ?? "";
  });
}

export async function onRow(page: Page, wanted: string): Promise<string[]> {
  const [title] = (await focusedName(page)).split(",");

  return differs("the focus", title, wanted);
}

export async function untilOn(page: Page, wanted: string, key: string): Promise<void> {
  for (let pressed = 0; pressed < MOST_KEYS; pressed += 1) {
    const [title] = (await focusedName(page)).split(",");

    if (title === wanted) {
      return;
    }

    await page.keyboard.press(key);
    await page.waitForTimeout(10);
  }

  throw new Error(`${key} does not reach "${wanted}", it is on "${await focusedName(page)}"`);
}

export async function goTo(page: Page, title: string): Promise<void> {
  if ((await page.locator('[role="tree"] :focus').count()) === 0) {
    await page.keyboard.press("ControlOrMeta+b");
    await turn(page);
  }

  await page.keyboard.press("Home");
  await untilOn(page, title, "ArrowDown");
}

export async function choose(page: Page, title: string, ...items: string[]): Promise<void> {
  await goTo(page, title);
  await page.keyboard.press("Shift+F10");
  await page.locator('[role="menu"]:focus-within, [role="menu"]:focus').first().waitFor();

  for (const [at, item] of items.entries()) {
    await untilOn(page, item, "ArrowDown");
    await page.keyboard.press(at < items.length - 1 ? "ArrowRight" : "Enter");
    await turn(page);
  }

  await turn(page);
}

async function played(browser: Browser, one: Played): Promise<string[]> {
  const core = await startCore(structuredClone(one.state), one.more, one.answers);
  const { page, faults, close } = await openPage(browser, core, one.look);

  try {
    return [...(await one.play(page, core)), ...faults];
  } catch (error) {
    return [String(error).split("\n").slice(0, 4).join(" | "), ...faults];
  } finally {
    await close();
    await core.stop();
  }
}

export async function playStubbed(browser: Browser, cases: Played[]): Promise<string[]> {
  const faults: string[] = [];

  for (const one of cases) {
    const found = await played(browser, one);

    faults.push(...found.map((fault) => `${one.name}: ${fault}`));
  }

  return faults;
}
