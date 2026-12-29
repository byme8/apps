import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Locator, Page } from "../../web/node_modules/@playwright/test";
import { type App, type Look, say, untilIdle } from "../checks/app";
import { panelOf, untilFocused } from "../checks/support/acting";
import {
  BESIDE,
  folderRow,
  messageOf,
  newThread,
  openThread,
  threadRow,
} from "../checks/support/threads";
import { LIST } from "../pictures/subjects";
import { SUBJECTS } from "../pictures/threads";
import type { Scene } from "../snapshots";

type Play = (page: Page, app: App) => Promise<void>;
type Drawn = Pick<Scene, "start" | "look" | "moves"> & { play: Play };

const LOGIN = "Fix the login page";
const ROWS = "Measure the rows of the list again when the window becomes narrower";
const WHY = "Why does the total differ from the sum of the rows?";
const SMALLEST = { width: 480, height: 360 };
const NARROW = { width: 600, height: 700 };
const OVER = "ControlOrMeta+b";

const IN_DARK = [
  "threads-several",
  "threads-working",
  "threads-filter",
  "threads-over",
  "threads-draft",
  "title-menu",
  "title-rename",
  "quit",
];

function titleOf(page: Page, title: string): Locator {
  return page.getByRole("button", { name: `Actions for “${title.slice(0, 30)}` });
}

function filterOf(page: Page): Locator {
  return page.getByRole("combobox", { name: "Filter by folder" });
}

async function answered(page: Page, title: string): Promise<void> {
  await say(page, `${title}\nthink`);
  await untilIdle(page, "I clear both in the same place");
}

async function addFolder(page: Page, app: App, path: string): Promise<void> {
  const folder = join(app.room.root, path);

  mkdirSync(folder, { recursive: true });
  await filterOf(page).click();
  await page.getByRole("option", { name: "Add folder…" }).click();
  await app.hear("choose folder");
  app.tell(`folder ${folder}`);

  await page.getByRole("heading", { name: /^What should we build/ }).waitFor();
}

async function newThreadIn(page: Page, folder: string): Promise<void> {
  const name = `What should we build in Folder: ${folder} ?`;

  await folderRow(page, folder).hover();
  await page.getByRole("button", { name: `New thread in ${folder}` }).click();
  await page.getByRole("heading", { name }).waitFor();
}

async function several(page: Page, app: App): Promise<void> {
  await answered(page, ROWS);
  await addFolder(page, app, "harness-shop");
  await answered(page, "Round the prices");
  await newThreadIn(page, "harness-shop");
  await messageOf(page).fill(WHY);
  await newThreadIn(page, "harness-web-demo");
  await answered(page, LOGIN);
  await page.mouse.move(700, 600);
}

async function atWork(page: Page): Promise<void> {
  for (const [title, message] of [
    ["Fix the login page", "steps slow"],
    ["Round the prices", "steps slow"],
    ["Which layout fits", "question"],
    ["Read the settings", "error"],
    ["Clean up the list", "permissions"],
  ] as const) {
    await say(page, `${title}\n${message}`);
    await newThread(page);
  }

  await openThread(page, "Clean up the list");
  await panelOf(page).waitFor();
  await page.mouse.move(700, 600);
}

async function twoNarrow(page: Page): Promise<void> {
  await answered(page, LOGIN);
  await page.keyboard.press("ControlOrMeta+n");
  await page.getByRole("heading", { name: /^What should we build/ }).waitFor();
  await answered(page, ROWS);
}

async function renaming(page: Page): Promise<void> {
  await titleOf(page, LOGIN).focus();
  await page.keyboard.press("F2");
  await untilFocused(page, "Name");
}

const SEVERAL: Record<string, Play> = {
  "threads-several": async () => undefined,
  "threads-filter": (page) => filterOf(page).click(),
  "threads-filtered": async (page) => {
    await folderRow(page, "harness-shop").click({ button: "right" });
    await page.getByRole("menuitem", { name: "Show only this folder" }).click();
    await folderRow(page, "harness-web-demo").waitFor({ state: "detached" });
  },
  "threads-folder-menu": (page) => folderRow(page, "harness-shop").click({ button: "right" }),
  "threads-draft": (page) => openThread(page, WHY),
  "threads-draft-hover": async (page) => {
    await threadRow(page, WHY).hover();
    await page.locator('[data-slot="tooltip-popup"]').waitFor();
  },
  "threads-draft-menu": async (page) => {
    await threadRow(page, WHY).focus();
    await page.keyboard.press("Shift+F10");
  },
  "threads-discard-draft": async (page) => {
    await threadRow(page, WHY).focus();
    await page.keyboard.press("Delete");
    await page.getByRole("alertdialog").waitFor();
  },
  "threads-new-row": (page) => page.keyboard.press("ControlOrMeta+n"),
  "title-menu": (page) => titleOf(page, LOGIN).click(),
  "title-rename": renaming,
  "title-rename-empty": async (page) => {
    await renaming(page);
    await page.keyboard.press("Backspace");
    await page.keyboard.press("Enter");
    await page.getByRole("alertdialog").getByRole("alert").waitFor();
  },
  "text-menu": async (page) => {
    await messageOf(page).fill("Now the other page");
    await page.keyboard.press("Shift+F10");
  },
};

const NARROWED: Record<string, { look: Look; play: Play }> = {
  "threads-narrow": { look: NARROW, play: async () => undefined },
  "threads-over": { look: NARROW, play: (page) => page.keyboard.press(OVER) },
  "threads-smallest": { look: SMALLEST, play: async () => undefined },
  "threads-over-smallest": { look: SMALLEST, play: (page) => page.keyboard.press(OVER) },
  "title-menu-smallest": { look: SMALLEST, play: (page) => titleOf(page, ROWS).click() },
  "title-rename-smallest": {
    look: SMALLEST,
    play: async (page) => {
      await titleOf(page, ROWS).focus();
      await page.keyboard.press("F2");
    },
  },
};

const ALONE: Record<string, Drawn> = {
  "threads-empty": {
    start: { folder: null },
    look: BESIDE,
    play: (page) => page.getByText("No threads yet").waitFor(),
  },
  "threads-working": { moves: true, play: atWork },
  "threads-broken-file": {
    start: {
      prepare: ({ data }) => {
        mkdirSync(data);
        writeFileSync(join(data, "harness.db"), "this is not a database");
      },
    },
    play: (page) => page.getByTestId("note").waitFor(),
  },
  "threads-title-long": {
    look: { width: 660, height: 480 },
    play: twoNarrow,
  },
  "title-same-folders": {
    play: async (page, app) => {
      await addFolder(page, app, "shop/app");
      await answered(page, "Round the prices");
      await addFolder(page, app, "demo/app");
      await answered(page, LOGIN);
    },
  },
  quit: {
    moves: true,
    play: async (page) => {
      await atWork(page);
      await page.keyboard.press("ControlOrMeta+q");
      await page.getByRole("alertdialog").waitFor();
    },
  },
};

const DRAWN: Record<string, Drawn> = {
  ...ALONE,
  ...Object.fromEntries(
    Object.entries(SEVERAL).map(([name, play]) => [
      name,
      { play: async (page: Page, app: App) => several(page, app).then(() => play(page, app)) },
    ]),
  ),
  ...Object.fromEntries(
    Object.entries(NARROWED).map(([name, { look, play }]) => [
      name,
      { look, play: async (page: Page, app: App) => twoNarrow(page).then(() => play(page, app)) },
    ]),
  ),
};

function scene([name, { play, ...rest }]: [string, Drawn], appearance: "light" | "dark"): Scene {
  return {
    ...rest,
    name: appearance === "dark" ? `${name}-dark` : name,
    appearance,
    subject: SUBJECTS[name] ?? [LIST],
    play: (page, _, app) => play(page, app),
  };
}

export const scenes: Scene[] = [
  ...Object.entries(DRAWN).map((drawn) => scene(drawn, "light")),
  ...Object.entries(DRAWN)
    .filter(([name]) => IN_DARK.includes(name))
    .map((drawn) => scene(drawn, "dark")),
];
