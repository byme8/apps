import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

import type { Browser } from "../../../web/node_modules/@playwright/test";
import { startApp } from "../app";
import { settle, untilFocused } from "../support/acting";
import { allOf, checkedOnDesk, type OnDesk } from "../support/console/desk";
import {
  ask,
  button,
  type Desk,
  openForm,
  play,
  REPLIED,
  reply,
  says,
  use,
} from "../support/console/moves";
import { inRoom, newThread, same, until } from "../support/threads";

const MOST_WAITED_MS = 1_000;
const NOT_SHOWN = "Show a page from this file first.";

async function largeChanges({ console, main }: Desk): Promise<number> {
  await button(main, "Open large").last().focus();
  await main.keyboard.press("Enter");

  const large = main.getByRole("region").or(main.getByRole("dialog")).locator("iframe").last();
  const shown = await large.getAttribute("src");
  const isNew = async (): Promise<boolean> => (await large.getAttribute("src")) !== shown;

  await (
    await openForm(console, "Change its source")
  )
    .getByLabel("Page", { exact: true })
    .fill("<h1>Another page</h1>");

  const changed = Date.now();

  await button(console, "Change source").click();
  await until(isNew, "a new page in the large view");

  return Date.now() - changed;
}

async function pages(desk: Desk): Promise<string[]> {
  const { console, main } = desk;
  const frames = main.locator("[data-entry] iframe");

  await ask(desk);
  await use(console, "Page", "Show page");
  await frames.first().waitFor();
  await use(console, "Blocked page", "Show page");
  await main.getByText(/example\.com.*api\.github\.com|api\.github\.com.*example\.com/).waitFor();

  const early = await openForm(console, "Change its source");

  await button(console, "Change source").click();
  await early.waitFor({ state: "detached" });
  await says(console, NOT_SHOWN);
  await use(console, "Page from a file", "Show page");
  await frames.nth(2).waitFor();
  await settle(main);

  const before = await frames.nth(2).getAttribute("src");

  await use(console, "Change its source", "Change source");
  await settle(main);

  const after = await frames.nth(2).getAttribute("src");

  const waited = await largeChanges(desk);
  const isRefused = await console.getByText(NOT_SHOWN).count();

  return [
    ...same("the page in the reply after a change", after, before),
    ...same("a refusal that is over", isRefused, 0),
    ...same("the large view was new within 1 s", waited < MOST_WAITED_MS, true),
  ];
}

async function save({ console }: Desk, name: string): Promise<void> {
  await button(console, "End turn").click();
  await says(console, "Turn ended.");
  await button(console, "Save as scenario").click();
  await untilFocused(console, "Name");
  await console.keyboard.type(name);
  await console.keyboard.press("Tab");
  await console.keyboard.type(`What ${name} shows`);
  await console.keyboard.press("Enter");
  await says(console, `Saved as ${name}. It is listed under Saved.`);
}

const makes: OnDesk<string[]> = async (desk) => {
  await ask(desk);
  await reply(desk);
  await use(desk.console, "Read", "Run");
  await save(desk, "my-turn");
  await ask(desk, "A page");
  await use(desk.console, "Page from a file", "Show page");
  await desk.main.locator("[data-entry] iframe").waitFor();
  await save(desk, "my-page");
  await button(desk.console, "Save as scenario").click();
  await desk.console.getByLabel("Name", { exact: true }).fill("my-page");
  await button(desk.console, "Save scenario").click();
  await says(desk.console, "A scenario with this name already exists.");

  return [];
};

const plays: OnDesk<string[]> = async ({ console, main }) => {
  await newThread(main);
  await play(console, "Saved", "my-turn");
  await main.locator('[data-entry][data-kind="text"]').getByText(REPLIED).last().waitFor();

  await main
    .getByRole("button", { name: /^Read src\/list\.ts/ })
    .last()
    .waitFor();

  await newThread(main);
  await play(console, "Saved", "my-page");
  await main.locator("[data-entry] iframe").waitFor();

  return [];
};

async function savedAgain(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await checkedOnDesk({ browser, room }, makes);
    const files = readdirSync(join(room.root, "scenarios")).sort();
    const again = await checkedOnDesk({ browser, room, folder: null }, plays);

    return [...first, ...same("the files", files, ["my-page.json", "my-turn.json"]), ...again];
  });
}

function isLetIn(link: string, Origin: string): Promise<boolean> {
  const socket = new WebSocket(link, { headers: { Origin } });

  return new Promise((answer) => {
    socket.addEventListener("open", () => {
      socket.close();
      answer(true);
    });

    socket.addEventListener("error", () => answer(false));
  });
}

async function leftOut(): Promise<string[]> {
  const app = await startApp();
  let hasConsole = false;

  void app.heard("open console ").then(
    () => (hasConsole = true),
    () => undefined,
  );

  try {
    const { origin, searchParams } = new URL(app.address);
    const link = searchParams.get("link") ?? "";
    const isLet = await isLetIn(link.replace(/main$/, "console"), origin);
    const isMainLet = await isLetIn(link, origin);

    await until(() => existsSync(app.room.data), "the data folder");
    await Bun.sleep(500);

    return [
      ...same("a console with --no-console", hasConsole, false),
      ...same("a console that nobody opened is let in", isLet, false),
      ...same("the main window is let in", isMainLet, true),
    ];
  } finally {
    await app.stop();
  }
}

export function check(browser: Browser): Promise<string[]> {
  return allOf({
    pages: checkedOnDesk({ browser }, pages),
    "a saved scenario": savedAgain(browser),
    "without a console": leftOut(),
  });
}
