import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Frame, Page } from "../../../web/node_modules/@playwright/test";
import { type App, type Room, say, type Start, untilIdle } from "../app";
import { type Case, playAll } from "../support/cases";
import { openSettings, untilWorn } from "../support/settings/page";
import { openShell, panelOf } from "../support/terminal/shell";
import { same, until } from "../support/threads";

const FOLLOWING: Start = { env: { A_APPEARANCE: "" } };
const REPLY = "The line under the page says";

type Worn = { scheme: string; background: string };

function sharedFile({ home }: Room): string {
  return join(home, ".apps", "appearance.txt");
}

function radio(page: Page, name: string) {
  return page.getByRole("radio", { name });
}

function wornBy(frame: Frame | Page): Promise<Worn> {
  return frame.evaluate(() => {
    const style = getComputedStyle(document.documentElement);

    return {
      scheme: style.colorScheme,
      background: style.getPropertyValue("--background").trim(),
    };
  });
}

function pagesIn(page: Page): Frame[] {
  return page.frames().filter((frame) => frame.url().includes("/page/"));
}

async function untilPagesWear(page: Page, scheme: string, count: number): Promise<string[]> {
  await until(async () => {
    const worn = await Promise.all(pagesIn(page).map(wornBy));

    return worn.length === count && worn.every((one) => one.scheme === scheme);
  }, `${count} pages in ${scheme}`);

  const { background } = await wornBy(page);
  const worn = await Promise.all(pagesIn(page).map(wornBy));

  return worn.flatMap((one) => same("the background of a page", one.background, background));
}

function coloursOfShell(page: Page): Promise<string[]> {
  return page.locator("[data-shell]").evaluate((shell) => {
    const rows = shell.querySelector(".xterm-rows");
    const view = shell.querySelector(".xterm-scrollable-element") ?? shell;

    return [getComputedStyle(rows ?? shell).color, getComputedStyle(view).backgroundColor];
  });
}

async function turnsPages(page: Page, app: App, browser: Browser): Promise<string[]> {
  await say(page, "page-blocked");
  await untilIdle(page, REPLY);
  await openShell(page);

  const settings = await openSettings(page, app, browser);
  const light = await coloursOfShell(page);
  const first = await untilPagesWear(page, "light", 1);

  await radio(settings.page, "Dark").click();
  await untilWorn([page, settings.page], true);

  const inReply = await untilPagesWear(page, "dark", 1);
  const dark = await coloursOfShell(page);

  await page.getByRole("button", { name: "Open large" }).first().click({ force: true });

  const large = await untilPagesWear(page, "dark", 2);

  writeFileSync(sharedFile(app.room), "light");
  await untilWorn([page, settings.page], false);

  const back = await untilPagesWear(page, "light", 2);

  await settings.close();

  return [
    ...first,
    ...inReply,
    ...large,
    ...back,
    ...same("the terminal is there", await panelOf(page).count(), 1),
    ...same("letters of the terminal differ", light[0] === dark[0], false),
    ...same("its background differs", light[1] === dark[1], false),
    ...settings.faults,
  ];
}

async function followsSystem(page: Page, app: App, browser: Browser): Promise<string[]> {
  const settings = await openSettings(page, app, browser);
  const both = [page, settings.page];

  const wears = (colorScheme: "light" | "dark") =>
    Promise.all(both.map((one) => one.emulateMedia({ colorScheme })));

  await radio(settings.page, "System").and(settings.page.locator("[data-checked]")).waitFor();
  await wears("dark");
  await untilWorn(both, true);
  await wears("light");
  await untilWorn(both, false);
  await radio(settings.page, "Light").click();
  await until(() => existsSync(sharedFile(app.room)), "the shared file");
  await wears("dark");
  await untilWorn(both, false);
  await radio(settings.page, "System").click();
  await untilWorn(both, true);

  const kept = readFileSync(sharedFile(app.room), "utf8");
  const files = readdirSync(join(app.room.home, ".apps"));
  const left = files.filter((name) => name.startsWith("appearance"));

  rmSync(sharedFile(app.room));
  writeFileSync(sharedFile(app.room), "nonsense");
  await wears("light");
  await untilWorn(both, false);
  await radio(settings.page, "System").and(settings.page.locator("[data-checked]")).waitFor();
  await settings.close();

  return [
    ...same("the shared file", kept, "system"),
    ...same("files beside it", left, ["appearance.txt"]),
    ...settings.faults,
  ];
}

async function cannotSave(page: Page, app: App, browser: Browser): Promise<string[]> {
  const settings = await openSettings(page, app, browser);
  const problem = settings.page.getByRole("alert");

  await radio(settings.page, "Dark").click();
  await problem.waitFor();
  await untilWorn([page, settings.page], true);
  await page.waitForTimeout(2_500);
  await untilWorn([page, settings.page], true);

  const said = await problem.innerText();

  rmSync(join(app.room.home, ".apps"));
  mkdirSync(join(app.room.home, ".apps"));
  await radio(settings.page, "Light").click();
  await problem.waitFor({ state: "hidden" });
  await untilWorn([page, settings.page], false);
  await settings.close();

  return [
    ...same("the sentence", said.startsWith("Theme not saved: "), true),
    ...same("the file after all", readFileSync(sharedFile(app.room), "utf8"), "light"),
    ...settings.faults,
  ];
}

export function check(browser: Browser): Promise<string[]> {
  const theme = (
    name: string,
    play: (page: Page, app: App, browser: Browser) => Promise<string[]>,
    more: Start = {},
  ): Case => ({
    name,
    start: { ...FOLLOWING, ...more },
    play: (page, app) => play(page, app, browser),
  });

  return playAll(browser, [
    theme("pages and a terminal", turnsPages),
    theme("the system", followsSystem),
    theme("a file that cannot be written", cannotSave, {
      prepare: ({ home }) => writeFileSync(join(home, ".apps"), ""),
    }),
  ]);
}
