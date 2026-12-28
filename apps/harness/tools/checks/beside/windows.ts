import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, type Opened, type Room, type Start } from "../app";
import { untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { pageOf } from "../support/windows";

const SOON_MS = 2_500;
const FOLLOWING: Start = { env: { A_APPEARANCE: "" } };

function sharedFile({ home }: Room): string {
  return join(home, ".apps", "appearance.txt");
}

function gear(page: Page) {
  return page.getByRole("button", { name: "Settings", exact: true }).first();
}

function untilDark(page: Page, isDark: boolean): Promise<unknown> {
  const shade = page.locator(isDark ? "html.dark" : "html:not(.dark)");

  return shade.waitFor({ state: "attached", timeout: SOON_MS });
}

async function opened(page: Page, app: App, browser: Browser): Promise<Opened> {
  await gear(page).click();

  const settings = await pageOf(browser, app, "settings");

  await settings.page.getByRole("heading", { name: "Harnesses" }).waitFor();

  return settings;
}

async function comesAndGoes(page: Page, app: App, browser: Browser): Promise<string[]> {
  const settings = await opened(page, app, browser);

  await page.keyboard.press("ControlOrMeta+,");
  await app.heard("come_forward settings");
  app.tell("closed settings");
  await settings.close();
  await page.keyboard.press("ControlOrMeta+,");

  const again = await pageOf(browser, app, "settings");

  await again.page.reload();
  await again.page.getByRole("heading", { name: "Harnesses" }).waitFor();
  await again.page.keyboard.press("Escape");
  await app.heard("close settings");
  await again.close();

  const third = await opened(page, app, browser);

  await third.page.keyboard.press("ControlOrMeta+w");
  await app.heard("close settings");
  await third.close();

  return [...settings.faults, ...again.faults, ...third.faults];
}

async function choosesMode(page: Page, app: App, browser: Browser): Promise<string[]> {
  const { page: settings, faults, close } = await opened(page, app, browser);
  const select = settings.getByRole("combobox", { name: /^Permission mode for Fake agent/ });
  const list = settings.getByRole("listbox");

  await select.focus();
  await settings.keyboard.press("Enter");
  await list.waitFor();
  await settings.keyboard.press("Escape");
  await list.waitFor({ state: "hidden" });
  await untilFocused(settings, "Permission mode for Fake agent: Set by Fake agent");
  await select.click();
  await settings.getByRole("option", { name: "Plan", exact: true }).click();
  await settings.getByRole("combobox", { name: "Permission mode for Fake agent: Plan" }).waitFor();
  await list.waitFor({ state: "hidden" });
  await settings.getByRole("button", { name: "Check again" }).click();
  await settings.getByRole("button", { name: "Check again" }).waitFor();
  await close();

  return faults;
}

async function wearsDark(page: Page, app: App, browser: Browser): Promise<string[]> {
  const { page: settings, faults, close } = await opened(page, app, browser);
  const file = sharedFile(app.room);

  await settings.getByRole("radio", { name: "Dark" }).click();
  await Promise.all([untilDark(page, true), untilDark(settings, true)]);

  const kept = readFileSync(file, "utf8");
  const files = readdirSync(join(app.room.home, ".apps")).filter((name) => name.endsWith(".tmp"));

  await Bun.write(file, "light");
  await Promise.all([untilDark(page, false), untilDark(settings, false)]);
  await settings.getByRole("radio", { name: "Light", checked: true }).waitFor();
  await close();

  return [
    ...faults,
    ...(kept === "dark" ? [] : [`the shared file holds ${JSON.stringify(kept)}`]),
    ...files.map((name) => `${name} is left`),
  ];
}

async function isForced(page: Page, app: App, browser: Browser): Promise<string[]> {
  const { page: settings, faults, close } = await opened(page, app, browser);

  await settings.getByText("Set by A_APPEARANCE for this run.").waitFor();
  await settings.getByRole("radio", { name: "Dark" }).click();
  await Promise.all([untilDark(page, true), untilDark(settings, true)]);
  await close();

  return [...faults, ...(existsSync(sharedFile(app.room)) ? ["the shared file is written"] : [])];
}

async function hasConsole(page: Page, app: App, browser: Browser): Promise<string[]> {
  const console = await pageOf(browser, app, "console");

  app.tell("closed console");
  await console.close();
  await gear(page).waitFor();

  return console.faults;
}

async function leadsThere(page: Page, app: App, browser: Browser): Promise<string[]> {
  await page.getByRole("textbox", { name: "Message", exact: true }).fill("Hello");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Open Settings" }).click();

  const { page: settings, faults, close } = await pageOf(browser, app, "settings");

  await settings.getByText("CLI missing").waitFor();
  await settings.getByRole("button", { name: "Copy the command for Fake agent" }).click();
  await settings.getByRole("button", { name: "Copied the command for Fake agent" }).waitFor();
  await app.heard("copy ");
  await close();

  return faults;
}

type Play = (page: Page, app: App, browser: Browser) => Promise<string[]>;

export async function check(browser: Browser): Promise<string[]> {
  const played = (name: string, play: Play, more: Partial<Case> = {}): Case => {
    return { name, play: (page, app) => play(page, app, browser), ...more };
  };

  return playAll(browser, [
    played("the settings beside the main window", comesAndGoes),
    played("the settings from the narrow window", comesAndGoes, { look: { width: 480 } }),
    played("a mode for new threads", choosesMode),
    played("dark for every app", wearsDark, { start: FOLLOWING }),
    played("a forced appearance", isForced),
    played("the console beside the main window", hasConsole, { start: { hasConsole: true } }),
    played("from a missing agent to the settings", leadsThere, {
      start: { env: { HARNESS_FAKE_FIRST: "missing", HARNESS_FAKE_SECOND: "none" } },
    }),
  ]);
}
