import type { Browser, Page } from "../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "./app";
import { focusedIn, rowOf, settle } from "./support/acting";
import { type Case, playAll } from "./support/cases";
import { untilAsHighAsContent } from "./support/pages/shown";
import { walk } from "./support/reach/walk";
import { answeredThreads, messageOf, same, threadRow } from "./support/threads";
import { pageOf } from "./support/windows";

type State = {
  go: (page: Page, app: App) => Promise<void>;
  wanted: (string | RegExp)[];
  spared?: RegExp[];
  isOwnRoom?: boolean;
};

type Pressed = { name: string; press: (page: Page) => Promise<void> };

const RUN = /^Read 1 file, changed 3 files/;
const SUB_AGENT = /^Find the exporter/;

const ONE = async (page: Page): Promise<void> => answeredThreads(page, ["A"]);
const TWO = async (page: Page): Promise<void> => answeredThreads(page, ["A", "B"]);

const AROUND = [
  "Search threads",
  "Filter by folder",
  "New group",
  "New thread",
  "Settings",
  "Usage",
  "Terminal",
  "Thread details",
  "Message",
];

function button(page: Page, name: string | RegExp) {
  return page.getByRole("button", { name, exact: typeof name === "string" }).first();
}

async function withSubAgents(page: Page): Promise<void> {
  await say(page, "sub-agents");
  await button(page, SUB_AGENT).waitFor();
}

const STATES: Record<string, State> = {
  "a draft": {
    go: async () => undefined,
    wanted: [...AROUND, "Folder: harness-demo", "Actions for “New thread”"],
  },
  "a reply": {
    go: TWO,
    wanted: [...AROUND, "B, Fake agent", "Copy the response", /^Options: /, /^Open the folder/],
  },
  "tools and a diff": {
    go: async (page) => {
      await say(page, "tools");
      await button(page, RUN).click();
      await rowOf(page, "Edit src/list/scroll.rs").click();
      await button(page, /^Show \d+ unchanged/).waitFor();
    },
    wanted: [RUN, /^Edit src\/list/, "Show 20 unchanged lines", "Show 18 unchanged lines"],
  },
  permissions: {
    go: (page) => say(page, "permissions"),
    wanted: ["Next request", "Yes", "No", "Stop", /^Permission: /],
  },
  questions: {
    go: (page) => say(page, "questions"),
    wanted: ["Decline", "Columns", "Stop", /^Your own answer/],
  },
  "a problem": { go: (page) => say(page, "crash"), wanted: ["Retry"] },
  "a waiting message": {
    go: async (page) => {
      await say(page, "steps slow");
      await button(page, "Stop").waitFor();
      await messageOf(page).fill("next");
      await page.keyboard.press("ControlOrMeta+Enter");
      await button(page, "Edit waiting message 1").waitFor();
    },
    wanted: ["Steer waiting message 1 now", "Edit waiting message 1", "Remove waiting message 1"],
  },
  "a page": {
    go: async (page) => {
      await say(page, "page");
      await untilIdle(page, "one slow build");
    },
    wanted: ["Open large"],
  },
  "a page that is open large": {
    go: async (page) => {
      await say(page, "page");
      await untilIdle(page, "one slow build");
      await untilAsHighAsContent(page);
      await button(page, "Open large").click();
      await button(page, "Reload").waitFor();
    },
    wanted: ["Back to conversation", "Reload"],
  },
  "sub-agents": { go: withSubAgents, wanted: [SUB_AGENT, /^Run the tests/] },
  "a sub-agent": {
    go: async (page) => {
      await withSubAgents(page);
      await button(page, SUB_AGENT).click();
      await button(page, "Back to the thread").waitFor();
    },
    wanted: ["Back to the thread", "Copy the code"],
  },
  options: {
    go: async (page) => {
      await ONE(page);
      await button(page, /^Options: /).click();
      await page.getByRole("listbox", { name: "Model" }).waitFor();
    },
    wanted: ["Provider", "Search models", "Model", "Effort", /^Mode: /, /^Agent: /],
    isOwnRoom: true,
  },
  search: {
    go: async (page) => {
      await TWO(page);
      await page.getByRole("searchbox", { name: "Search threads" }).fill("fake");
      await button(page, "Clear thread search").waitFor();
    },
    wanted: ["Clear thread search", "B, Fake agent"],
    spared: [/^B, /],
  },
  "settled threads": {
    go: async (page) => {
      await TWO(page);
      await threadRow(page, "A").focus();
      await page.keyboard.press("ControlOrMeta+Shift+s");
      await button(page, "Settled, 1 thread").click();
      await button(page, "Back to the threads").waitFor();
    },
    wanted: ["Back to the threads", /^A, Fake agent/],
  },
  "a name": {
    go: async (page) => {
      await ONE(page);
      await threadRow(page, "A").focus();
      await page.keyboard.press("F2");
      await page.getByRole("alertdialog").waitFor();
    },
    wanted: ["Name", "Cancel", "Rename"],
    isOwnRoom: true,
  },
  "threads over the conversation": {
    go: async (page) => {
      await ONE(page);
      await page.setViewportSize({ width: 600, height: 700 });
      await settle(page);
      await page.keyboard.press("ControlOrMeta+b");
      await settle(page);
    },
    wanted: ["Search threads", "New thread", "A, Fake agent"],
    isOwnRoom: true,
  },
};

async function reaches(page: Page, state: State): Promise<string[]> {
  const { wanted, spared = [], isOwnRoom } = state;

  await settle(page);

  if (!isOwnRoom) {
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  }

  const { reached, faults } = await walk(page, { spared });

  const missed = wanted.filter((one) => {
    return !reached.some((name) => (typeof one === "string" ? name === one : one.test(name)));
  });

  return [...missed.map((one) => `Tab does not stop on ${String(one)}`), ...faults];
}

const PRESSED: Pressed[] = [
  { name: "details", press: (page) => button(page, "Thread details").click() },
  { name: "copy", press: (page) => button(page, "Copy the response").click() },
  { name: "settings", press: (page) => button(page, "Settings").click() },
  {
    name: "a menu that is left",
    press: async (page) => {
      await button(page, /^Actions for/).click();
      await page.getByRole("menu").waitFor();
      await page.keyboard.press("Escape");
    },
  },
];

async function givesFocusBack(page: Page): Promise<string[]> {
  const faults: string[] = [];

  await ONE(page);

  for (const { name, press } of PRESSED) {
    await messageOf(page).focus();
    await press(page);
    await settle(page);
    faults.push(...same(`the focus after a click on ${name}`, await focusedIn(page), "Message"));
  }

  return faults;
}

async function settings(browser: Browser, page: Page, app: App): Promise<string[]> {
  await button(page, "Settings").click();

  const opened = await pageOf(browser, app, "settings");

  await opened.page.getByRole("heading", { name: "Harnesses" }).waitFor();

  const wanted = ["Light", /^Permission mode for Fake agent/, "Check again"];
  const faults = await reaches(opened.page, { go: ONE, wanted });

  await opened.close();

  return [...faults, ...opened.faults];
}

export function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = Object.entries(STATES).map(([name, state]) => ({
    name,
    play: async (page, app) => {
      await state.go(page, app);

      return reaches(page, state);
    },
  }));

  return playAll(browser, [
    ...cases,
    { name: "the settings", play: (page, app) => settings(browser, page, app) },
    { name: "a click", play: givesFocusBack },
  ]);
}
