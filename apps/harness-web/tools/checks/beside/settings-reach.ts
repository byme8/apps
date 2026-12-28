import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App } from "../app";
import { focusedIn, tabTo, settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { openSettings, selectOf } from "../support/settings/page";
import { enter, KEY, openShell, panelOf, PROMPT, untilShown } from "../support/terminal/shell";
import { same } from "../support/threads";
import { walked } from "../talk/reach";

const SMALLEST = { width: 480, height: 360 };
const LACKING = { env: { HARNESS_FAKE_FIRST: "old", HARNESS_FAKE_SECOND: "ready" } };
const LEAST_PANEL = 120;

const NAMES = [
  "Light",
  "Permission mode for Second fake agent: Set by Second fake agent",
  "Copy the command for Fake agent",
  "Check again",
];

const TREE = [
  '- region "Appearance"',
  '- radiogroup "Theme"',
  '- radio "Light" [checked]',
  '- region "New threads"',
  '- combobox "Permission mode for Second fake agent',
  '- region "Agent server"',
  '- heading "Fake agent" [level=3]',
];

function overflow(page: Page): Promise<number> {
  return page.evaluate(() => {
    const all = [...document.querySelectorAll("main *")];

    return all.filter((element) => element.getBoundingClientRect().right > innerWidth).length;
  });
}

async function isReached(page: Page, app: App, browser: Browser): Promise<string[]> {
  const { page: settings, faults, close } = await openSettings(page, app, browser);

  await settings.setViewportSize(SMALLEST);

  const { names, faults: rings } = await walked(settings);
  const tree = (await settings.locator("main").ariaSnapshot()).replaceAll("'", "");

  await settings.getByRole("radio", { name: "Light" }).focus();
  await settings.keyboard.press("ArrowRight");
  await settings.getByRole("radio", { name: "Dark", checked: true }).waitFor();
  await untilFocused(settings, "Dark");

  const wide = await overflow(settings);

  await settings.keyboard.press("Escape");
  await app.heard("close settings");
  await close();

  return [
    ...faults,
    ...rings,
    ...same("what Tab reaches", names.toSorted(), NAMES.toSorted()),
    ...TREE.filter((line) => !tree.includes(line)).map((line) => `the names lack ${line}`),
    ...same("elements wider than the window", wide, 0),
  ];
}

async function closesListFirst(page: Page, app: App, browser: Browser): Promise<string[]> {
  const { page: settings, faults, close } = await openSettings(page, app, browser);
  const list = settings.getByRole("listbox");

  await settings.setViewportSize(SMALLEST);
  await settle(settings);
  await selectOf(settings).focus();
  await settings.keyboard.press("Space");
  await list.waitFor();
  await untilFocused(settings, "Set by Fake agent");
  await settings.keyboard.press("End");
  await untilFocused(settings, "Bypass permissions");

  const isInView = await settings.locator("*:focus").evaluate((option) => {
    const { top, bottom } = option.getBoundingClientRect();

    return top >= 0 && bottom <= innerHeight;
  });

  await settings.keyboard.press("Escape");
  await list.waitFor({ state: "hidden" });
  await selectOf(settings).waitFor();

  const early = await app.hear("close settings", 500).then(
    () => true,
    () => false,
  );

  await settings.keyboard.press("Escape");
  await app.heard("close settings");
  await close();

  return [
    ...faults,
    ...same("the last mode is in view", isInView, true),
    ...same("the window closed with the list", early, false),
  ];
}

async function reachesTerminal(page: Page): Promise<string[]> {
  await tabTo(page, "Terminal", "Shift+Tab");
  await openShell(page, () => page.keyboard.press("Space"));

  const { y = 0, height = 0 } = (await panelOf(page).boundingBox()) ?? {};
  const box = await page.getByRole("textbox", { name: "Message", exact: true }).boundingBox();

  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");

  const kept = await focusedIn(page);

  await page.keyboard.press("Control+u");
  await enter(page, "clear");
  await untilShown(page, PROMPT);
  await page.keyboard.press(KEY);
  await untilFocused(page, "Message");
  await tabTo(page, "Settings", "Shift+Tab");

  return [
    ...same("the height of the panel", Math.round(height), LEAST_PANEL),
    ...same("it ends in the window", y + height <= SMALLEST.height + 1, true),
    ...same("the message field is above it", (box?.y ?? 0) + (box?.height ?? 0) <= y, true),
    ...same("the focus after Tab in the shell", kept, "Terminal"),
    ...same("elements wider than the window", await overflow(page), 0),
  ];
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    {
      name: "every control",
      start: LACKING,
      look: { ready: "main" },
      play: (page, app) => isReached(page, app, browser),
    },
    { name: "an open list", play: (page, app) => closesListFirst(page, app, browser) },
    { name: "the terminal", look: SMALLEST, play: reachesTerminal },
  ];

  return playAll(browser, cases);
}
