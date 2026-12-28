import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { config } from "../../cargo-args";
import {
  type App,
  argsOf,
  environment,
  inApp,
  type Look,
  makeRoom,
  openPage,
  removeRoom,
  type Room,
  say,
  type Start,
  untilIdle,
} from "../app";
import { settle } from "./acting";
import { namesOf } from "./words/reading";

export const NEW = "New thread";
export const BESIDE = { ready: "main" };

type Act = (page: Page, app: App) => Promise<string[]>;

export function listOf(page: Page): Locator {
  return page.getByRole("tree", { name: "Threads" });
}

export function threadRow(page: Page, title: string): Locator {
  return listOf(page).locator(`[data-row^="t:"][aria-label^=${JSON.stringify(title)}]`);
}

export function folderRow(page: Page, name: string): Locator {
  return listOf(page).locator(`[data-row^="f:"][aria-label^=${JSON.stringify(`${name},`)}]`);
}

export function messageOf(page: Page): Locator {
  return page.getByRole("textbox", { name: "Message", exact: true });
}

export async function rowNames(page: Page): Promise<string[]> {
  const names: string[] = [];

  for (const row of await listOf(page).getByRole("treeitem").all()) {
    names.push((await namesOf(row)).name);
  }

  return names;
}

export async function untilOpen(page: Page, title: string): Promise<void> {
  await threadRow(page, title).and(page.locator('[aria-selected="true"]')).waitFor();
}

export async function openThread(page: Page, title: string): Promise<void> {
  await threadRow(page, title).click();
  await untilOpen(page, title);
}

export async function newThread(page: Page): Promise<void> {
  await page
    .getByRole("complementary", { name: "Threads" })
    .getByRole("button", { name: NEW, exact: true })
    .click();

  await page.getByRole("heading", { name: /^What should we build/ }).waitFor();
  await untilOpen(page, NEW);
}

export async function until(is: () => boolean | Promise<boolean>, what: string): Promise<void> {
  const end = Date.now() + 10_000;

  while (!(await is())) {
    if (Date.now() > end) {
      throw new Error(`never: ${what}`);
    }

    await Bun.sleep(50);
  }
}

export function same(what: string, found: unknown, wanted: unknown): string[] {
  const one = JSON.stringify(found);
  const other = JSON.stringify(wanted);

  return one === other ? [] : [`${what} is ${one}, not ${other}`];
}

export async function inRoom(play: (room: Room) => Promise<string[]>): Promise<string[]> {
  const room = makeRoom();

  try {
    return await play(room);
  } finally {
    removeRoom(room);
  }
}

export function withPage(
  browser: Browser,
  { look = {}, ...start }: Start & { look?: Look },
  play: Act,
): Promise<string[]> {
  return inApp(start, async (app) => {
    const { page, faults, close } = await openPage(browser, app, look);

    try {
      return [...(await play(page, app)), ...faults];
    } finally {
      await close();
    }
  });
}

export async function startAgain(
  start: Start,
  room: Room,
): Promise<{ code: number; said: string }> {
  const app = Bun.spawn([config.exe, ...argsOf(start, room)], {
    stdin: "ignore",
    stdout: "ignore",
    stderr: "pipe",
    env: environment(start, room),
  });

  const said = await new Response(app.stderr).text();

  return { code: await app.exited, said };
}

export async function answeredThreads(page: Page, titles: string[]): Promise<void> {
  for (const [at, title] of titles.entries()) {
    if (at > 0) {
      await newThread(page);
    }

    await say(page, `${title}\nunknown`);
    await untilIdle(page, "I am a fake agent and play scenarios");
    await settle(page);
  }
}
