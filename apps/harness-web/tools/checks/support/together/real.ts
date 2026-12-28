import type { Browser, Locator, Page } from "../../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../../app";
import { untilNone } from "../../every";
import { settle } from "../acting";
import { shortened } from "../cases";
import { inRoom, openThread, withPage } from "../threads";
import { differs, rowsIn } from "./acting";

export const PLAN = "Plan the release";
export const HELP = "I am a fake agent and play scenarios";

export const TREE = [
  "1 Checkout | 1 Release | 2 Plan the release | 3 Exporter | 4 Columns | 4 Widths",
  "3 Release notes | 4 Round the prices",
].join(" | ");

export async function untilRows(page: Page, wanted: string, what = "the rows"): Promise<string[]> {
  return untilNone(async () => differs(what, await rowsIn(page), wanted));
}

export async function untilResting(page: Page): Promise<void> {
  const working = page.locator('[role="treeitem"][aria-label*=", Working"]');

  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await working.first().waitFor({ state: "detached" });
  await settle(page);
}

export async function buildTree(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\ntree-build`);

  const faults = await untilRows(page, TREE, "the built tree");

  await untilResting(page);

  return faults;
}

export async function answered(page: Page, title: string): Promise<void> {
  await say(page, `${title}\nunknown`);
  await untilIdle(page, HELP);
}

export async function useInTurn(page: Page, titles: string[]): Promise<void> {
  for (const title of titles) {
    await openThread(page, title);
    await answered(page, title);
  }

  await openThread(page, PLAN);
}

export const SETTLE = "ControlOrMeta+Shift+s";

export function dialogOf(page: Page): Locator {
  return page.getByRole("alertdialog");
}

export async function press(page: Page, name: string | RegExp): Promise<void> {
  await dialogOf(page).getByRole("button", { name, exact: true }).click();
  await dialogOf(page).waitFor({ state: "hidden" });
}

export async function untilHeld(page: Page, count: number): Promise<void> {
  const name = count === 1 ? "Settled, 1 thread" : `Settled, ${count} threads`;

  await page.getByRole("button", { name, exact: true }).waitFor();
}

export async function showSettled(page: Page): Promise<void> {
  await page.getByRole("button", { name: /^Settled, / }).click();
  await page.getByRole("heading", { name: "Settled" }).waitFor();
}

export async function showThreads(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Back to the threads" }).click();
  await page.getByRole("tree", { name: "Threads" }).waitFor();
}

type Play = (page: Page, app: App) => Promise<string[]>;

type Plays = { before: Play; after: Play; env?: Record<string, string> };

export function overRestart(
  browser: Browser,
  { before, after, env = {} }: Plays,
): Promise<string[]> {
  return inRoom(async (room) => [
    ...(await withPage(browser, { room, env }, before)),
    ...(await withPage(browser, { room, folder: null }, after)).map(
      (fault) => `after a restart, ${fault}`,
    ),
  ]);
}

export type Told = { name: string; play: (browser: Browser) => Promise<string[]> };

export async function tellAll(browser: Browser, told: Told[]): Promise<string[]> {
  const found = await Promise.all(
    told.map(async ({ name, play }) => {
      const faults = await play(browser).catch((error: unknown) => [shortened(error)]);

      return faults.map((fault) => `${name}: ${fault}`);
    }),
  );

  return found.flat();
}
