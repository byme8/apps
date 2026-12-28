import type { Browser, BrowserType, Page } from "../../../web/node_modules/@playwright/test";
import { type App, inApp, type Look, openPage, type Start } from "../app";

export type Check = {
  check: (browser: Browser) => Promise<string[]>;
  engines?: BrowserType[];
};

export type Case = {
  name: string;
  start?: Start;
  look?: Look;
  play: (page: Page, app: App) => Promise<string[]>;
};

const AT_ONCE = 4;
const LONGEST_FAULT = 600;

export function shortened(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error);
  const plain = Bun.stripANSI(text).trim();

  return plain.replaceAll(/\n+\s*/g, " | ").slice(0, LONGEST_FAULT);
}

async function played(browser: Browser, { start = {}, look, play }: Case): Promise<string[]> {
  return inApp(start, async (app) => {
    const { page, faults, close } = await openPage(browser, app, look);

    try {
      return [...(await play(page, app)), ...faults];
    } catch (error) {
      return [shortened(error), ...faults];
    } finally {
      await close();
    }
  });
}

export async function playAll(
  browser: Browser,
  cases: Case[],
  atOnce = AT_ONCE,
): Promise<string[]> {
  const found = new Map<string, string[]>();
  const left = [...cases];

  const work = async (): Promise<void> => {
    for (let next = left.shift(); next; next = left.shift()) {
      const { name } = next;

      try {
        found.set(name, await played(browser, next));
      } catch (error) {
        found.set(name, [shortened(error)]);
      }
    }
  };

  await Promise.all(Array.from({ length: atOnce }, work));

  return cases.flatMap(({ name }) => (found.get(name) ?? []).map((fault) => `${name}: ${fault}`));
}
