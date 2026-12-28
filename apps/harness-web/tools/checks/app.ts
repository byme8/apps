import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { Browser, Page } from "../../web/node_modules/@playwright/test";
import { config } from "../cargo-args";
import { Driver, LOG } from "./support/driving";
import type { Lines } from "./support/words/lines";
import { askOnce } from "./support/carrier/network";

export type Room = { root: string; folder: string; data: string; home: string };

export type Start = {
  appearance?: "light" | "dark";
  speed?: "slow" | "real" | "fast";
  env?: Record<string, string>;
  folder?: string | null;
  room?: Room;
  hasConsole?: boolean;
  prepare?: (room: Room) => void;
};

export type Look = {
  width?: number;
  height?: number;
  scale?: number;
  ready?: string;
  before?: () => void;
};

export type App = {
  address: string;
  pid: number;
  room: Room;
  tell: (line: string) => void;
  heard: Lines["heard"];
  hear: Lines["hear"];
  ended: Promise<number>;
  kill: () => Promise<void>;
  stop: () => Promise<void>;
};

export type Opened = { page: Page; faults: string[]; close: () => Promise<void> };

const LONGEST_WAIT_MS = 10_000;
const REFUSED_BY_POLICY = "csp";
const PLAIN_PROMPT = "PS1='%% '\n";
const OF_THE_USER = /^(HARNESS_|A_APPEARANCE$)/;

export function makeRoom(): Room {
  const root = mkdtempSync(join(tmpdir(), "harness-web-check-"));
  const folder = join(root, "harness-demo");
  const room = { root, folder, data: join(root, "data"), home: join(root, "home") };

  mkdirSync(room.folder);
  mkdirSync(room.home);
  writeFileSync(join(room.home, ".zshrc"), PLAIN_PROMPT);

  return room;
}

export function removeRoom({ root }: Room): void {
  rmSync(root, { recursive: true, force: true });
}

export function environment({ appearance = "light", speed = "fast", env }: Start, room: Room) {
  const kept = Object.entries(process.env).filter(([name]) => !OF_THE_USER.test(name));

  return {
    ...Object.fromEntries(kept),
    ...config.env,
    HOME: room.home,
    SHELL: "/bin/zsh",
    ZDOTDIR: room.home,
    HARNESS_DATA_DIR: room.data,
    HARNESS_SCENARIOS: join(room.root, "scenarios"),
    HARNESS_FAKE_SPEED: speed,
    HARNESS_FAKE_SECOND: "none",
    A_APPEARANCE: appearance,
    ...env,
  };
}

export function argsOf({ folder, hasConsole = false }: Start, room: Room): string[] {
  const at = folder === undefined ? room.folder : folder;
  const console = hasConsole ? [] : ["--no-console"];

  return ["--fake", ...console, "--browser", ...(at === null ? [] : ["--folder", at])];
}

function spawnApp(start: Start, room: Room) {
  return Bun.spawn([config.exe, ...argsOf(start, room)], {
    stdin: "pipe",
    stdout: "pipe",
    stderr: Bun.file(join(room.root, LOG)),
    env: environment(start, room),
  });
}

export async function startApp(start: Start = {}): Promise<App> {
  const room = start.room ?? makeRoom();

  start.prepare?.(room);

  const driver = new Driver(spawnApp(start, room), room, () => {
    if (!start.room) {
      removeRoom(room);
    }
  });

  const address = await driver.address();
  const { pid, ended, heard, hear, tell, kill, stop } = driver;

  return { address, pid, room, ended, heard, hear, tell, kill, stop };
}

async function untilDrawn(page: Page, ready: string | undefined): Promise<void> {
  const isFurther = /\/(settings|console)\.html$/.test(new URL(page.url()).pathname);

  if (ready !== undefined) {
    await page.locator(ready).first().waitFor();
  } else if (isFurther) {
    await page.locator("#root").waitFor({ state: "attached" });
  } else {
    const box = page.locator("main").getByRole("textbox");

    await box.or(page.getByTestId("conversation")).filter({ visible: true }).first().waitFor();
  }
}

export async function openPage(
  browser: Browser,
  { address }: Pick<App, "address">,
  look: Look = {},
) {
  const { width = 1300, height = 800, scale = 1, ready, before } = look;
  const isWebKit = browser.browserType().name() === "webkit";
  const faults: string[] = [];

  const context = await browser.newContext({
    viewport: { width, height },
    deviceScaleFactor: scale,
    permissions: isWebKit ? ["clipboard-read"] : ["clipboard-read", "clipboard-write"],
  });

  await askOnce(context);

  const page = await context.newPage();

  page.setDefaultTimeout(LONGEST_WAIT_MS);
  page.on("pageerror", ({ message }) => faults.push(`an error in the page: ${message}`));

  page.on("requestfailed", (request) => {
    const why = request.failure()?.errorText;
    const { pathname } = new URL(request.url());

    if (why !== REFUSED_BY_POLICY) {
      faults.push(`${pathname} was not loaded: ${why}`);
    }
  });

  if (before) {
    await page.addInitScript(before);
  }

  await page.goto(address);
  await untilDrawn(page, ready);

  return { page, faults, close: () => context.close() } satisfies Opened;
}

export async function say(page: Page, text: string): Promise<void> {
  const ready = page.locator('button[aria-label="Send"]:enabled');

  await page.getByRole("textbox", { name: "Message", exact: true }).fill(text);
  await ready.waitFor();
  await page.keyboard.press("Enter");
  await ready.waitFor({ state: "hidden" });
  await page.getByRole("heading", { name: /^What should we build/ }).waitFor({ state: "hidden" });
}

export async function untilIdle(page: Page, words: string): Promise<void> {
  await page.getByText(words).last().waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
}

export async function inApp<Told>(start: Start, run: (app: App) => Promise<Told>): Promise<Told> {
  const app = await startApp(start);

  try {
    return await run(app);
  } finally {
    await app.stop();
  }
}
