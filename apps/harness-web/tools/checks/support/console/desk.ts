import type { Browser } from "../../../../web/node_modules/@playwright/test";
import {
  type App,
  inApp,
  makeRoom,
  type Opened,
  openPage,
  removeRoom,
  type Room,
  type Start,
} from "../../app";
import { shortened } from "../cases";
import { BESIDE } from "../threads";
import { type Desk, openConsole } from "./moves";
import type { ConsoleScene } from "./scenes";

type Look = ConsoleScene["look"];
type Both = Desk & { app: App; opened: Opened };

export type OnDesk<Told> = (both: Both) => Promise<Told>;

export type DeskStart = Start & { browser: Browser; look?: Look };

const SEVERE = "error";
const LATE_MEASURE = "ResizeObserver loop completed with undelivered notifications";

export async function onDesk<Told>(
  { browser, look, ...start }: DeskStart,
  run: OnDesk<Told>,
): Promise<{ told: Told; faults: string[] }> {
  return inApp({ hasConsole: true, ...start }, async (app) => {
    const main = await openPage(browser, app, start.folder === null ? BESIDE : {});
    const opened = await openConsole(browser, app, look);

    opened.page.on("console", (said) => {
      if (said.type() === SEVERE) {
        opened.faults.push(`the console page says: ${said.text().slice(0, 200)}`);
      }
    });

    try {
      const told = await run({ app, opened, main: main.page, console: opened.page });

      const faults = [...main.faults, ...opened.faults];

      return { told, faults: faults.filter((fault) => !fault.includes(LATE_MEASURE)) };
    } finally {
      await opened.close();
      await main.close();
    }
  });
}

export async function checkedOnDesk(start: DeskStart, run: OnDesk<string[]>): Promise<string[]> {
  try {
    const { told, faults } = await onDesk(start, run);

    return [...told, ...faults];
  } catch (error) {
    return [shortened(error)];
  }
}

export async function inScene<Told>(
  start: DeskStart,
  scene: ConsoleScene,
  run: OnDesk<Told>,
): Promise<{ told: Told; faults: string[] }> {
  const room: Room = start.room ?? makeRoom();
  const { before, hasNoFolder, isDark, look, steps } = scene;
  const appearance = isDark ? "dark" : "light";
  const again = before !== undefined || hasNoFolder;

  try {
    if (before) {
      await inApp({ ...start, room }, async (app) => {
        const { page, close } = await openPage(start.browser, app);

        await before(page).finally(close);
      });
    }

    const desk: DeskStart = {
      appearance,
      ...start,
      room,
      ...(look ? { look } : {}),
      ...(again ? { folder: null } : {}),
    };

    return await onDesk(desk, async (both) => {
      await steps?.(both);

      return run(both);
    });
  } finally {
    if (!start.room) {
      removeRoom(room);
    }
  }
}

export async function allOf(parts: Record<string, Promise<string[]>>): Promise<string[]> {
  const found = Object.entries(parts).map(async ([name, faults]) => {
    return (await faults).map((fault) => `${name}: ${fault}`);
  });

  return (await Promise.all(found)).flat();
}
