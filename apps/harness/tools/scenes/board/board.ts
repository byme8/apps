import type { Page } from "../../../web/node_modules/@playwright/test";
import { type Look, say, type Start } from "../../checks/app";
import { panelOf, settle } from "../../checks/support/acting";
import { cardOf, holdOver, inColumn, moveBy, openMenu } from "../../checks/support/board/acting";
import { saveScenarios } from "../../checks/support/board/saved";
import { SMALLEST } from "../../checks/support/together/acting";
import { buildTree } from "../../checks/support/together/real";
import { messageOf, newThread, threadRow } from "../../checks/support/threads";
import type { Subject } from "../../pictures/subjects";
import type { Scene } from "../../snapshots";

type Play = (page: Page) => Promise<void>;
type Drawn = { play: Play; subject?: Subject; look?: Look; start?: Start };

const WIDE = { width: 1200, height: 800 };
const SAVED: Start = { prepare: saveScenarios };

async function switchOn(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Apparatus" }).click();
  await page.mouse.move(0, 0);
  await settle(page);
}

const SORTED = [
  { title: "Zoom for images", scenario: "sort-check", column: "needsYou" },
  { title: "Paint on props", scenario: "sort-parked", column: "parked" },
  { title: "Baked lighting", scenario: "sort-decide", column: "needsYou" },
  { title: "Review of the last commit", scenario: "sort-push", column: "ready" },
  { title: "Slow start", scenario: "sort-ready", column: "ready" },
  { title: "Table of sizes", scenario: "sort-unclear", column: "needsYou" },
];

type Begun = { title: string; scenario: string; mark: string };

async function begin(page: Page, { title, scenario, mark }: Begun): Promise<void> {
  await newThread(page);
  await say(page, `${title}\n${scenario}`);
  await threadRow(page, `${title}, Fake agent, ${mark}`).waitFor();
}

async function start(page: Page): Promise<void> {
  await buildTree(page);
  await begin(page, { title: "Fix the login page", scenario: "permissions", mark: "Permission" });
  await begin(page, { title: "Slow start", scenario: "error", mark: "Failed" });
  await begin(page, { title: "Find the exporter", scenario: "sub-agents-states", mark: "Working" });
}

async function showBoard(page: Page): Promise<void> {
  await newThread(page);
  await switchOn(page);
  await page.getByTestId("board").waitFor();
}

async function board(page: Page): Promise<void> {
  await start(page);
  await showBoard(page);
}

function onBoard(act: Play): Play {
  return async (page) => {
    await board(page);
    await act(page);
    await settle(page);
  };
}

async function few(page: Page): Promise<void> {
  await say(page, "Fix the login page\npermissions");
  await panelOf(page).waitFor();
  await switchOn(page);
  await page.getByTestId("board").waitFor();
}

async function finish(page: Page, title: string, scenario: string): Promise<void> {
  await newThread(page);
  await say(page, `${title}\n${scenario}`);
  await threadRow(page, title).waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
}

async function offers(page: Page): Promise<void> {
  await start(page);
  await finish(page, "Tidy the tests", "tidies");
  await finish(page, "Ship the fix", "ships");
  await finish(page, "Baked lighting", "chooses");
  await finish(page, "Zoom for images", "finishes");
  await showBoard(page);
  await inColumn(page, "ready", "Tidy the tests").waitFor();
  await inColumn(page, "ready", "Ship the fix").waitFor();
  await inColumn(page, "needsYou", "Baked lighting").getByText("Decide").waitFor();
  await inColumn(page, "needsYou", "Zoom for images").getByText("Check").waitFor();
  await moveBy(page, "Baked lighting", "Parked");
  await moveBy(page, "Zoom for images", "Done");
  await inColumn(page, "done", "Zoom for images").waitFor();
  await page.mouse.move(0, 0);
  await settle(page);
}

async function everyPlace(page: Page): Promise<void> {
  for (const { title, scenario } of SORTED) {
    await finish(page, title, scenario);
  }

  await showBoard(page);

  for (const { title, column } of SORTED) {
    await inColumn(page, column, title).waitFor();
  }

  await page.mouse.move(0, 0);
  await settle(page);
}

function onSorted(act: Play): Drawn {
  return {
    start: SAVED,
    play: async (page) => {
      await offers(page);
      await act(page);
      await settle(page);
    },
  };
}

async function ask(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Go: Ship the fix", exact: true }).click();
  await page.getByRole("button", { name: "Cancel", exact: true }).waitFor();
  await page.mouse.move(0, 0);
}

async function listBelow(page: Page): Promise<void> {
  const count = cardOf(page, "Plan the release").getByRole("button", { name: / threads? under / });

  await count.click();
  await page.mouse.move(0, 0);
}

async function openReady(page: Page): Promise<void> {
  await cardOf(page, "Tidy the tests").locator("[data-opens]").click();
  await page.getByRole("region", { name: "On the board" }).waitFor();
}

async function openOne(page: Page): Promise<void> {
  await cardOf(page, "Fix the login page").locator("[data-opens]").click();
  await panelOf(page).waitFor();
}

const PHONE = { width: 400, height: 800 };

async function openBox(page: Page): Promise<void> {
  await page.keyboard.press("Shift");
  await page.keyboard.press("Shift");
  await page.getByRole("dialog", { name: "New task" }).waitFor();
  await page.keyboard.type("Export fails on big files, and start is slow again");
}

function narrowed(act: Play): Play {
  return onBoard(async (page) => {
    await page.setViewportSize(PHONE);
    await settle(page);
    await act(page);
  });
}

const DRAWN: Record<string, Drawn> = {
  board: { play: board },
  "board-hover": { play: onBoard((page) => cardOf(page, "Slow start").hover()) },
  "board-drag": { play: onBoard((page) => holdOver(page, "Slow start", "parked")) },
  "board-sorted": { play: everyPlace },
  "board-places": onSorted(() => Promise.resolve()),
  "board-narrower": { ...onSorted(listBelow), look: { width: 760, height: 800 } },
  "board-move": onSorted((page) => openMenu(page, "Ship the fix")),
  "board-ask": onSorted(ask),
  "board-below": onSorted(listBelow),
  "board-foot": onSorted(openReady),
  "board-card": { play: onBoard(openOne) },
  "board-card-narrow": { play: narrowed(openOne) },
  "board-new-task": { play: onBoard(openBox) },
  "board-new-task-narrow": { play: narrowed(openBox) },
  "board-main": {
    play: onBoard(async (page) => {
      await page.getByRole("button", { name: "Conversation", exact: true }).click();
      await messageOf(page).waitFor();
    }),
  },
  "board-threads": {
    play: async (page) => {
      await few(page);
      await page.getByRole("button", { name: "Threads", exact: true }).click();
      await page.mouse.move(WIDE.width, WIDE.height);
      await settle(page);
    },
  },
  "board-empty": { play: switchOn },
  "board-small": { look: SMALLEST, play: few },
};

export const scenes: Scene[] = Object.entries(DRAWN).flatMap(([name, drawn]) => {
  const light: Scene = { name, appearance: "light", subject: "window", look: WIDE, ...drawn };

  return [light, { ...light, name: `${name}-dark`, appearance: "dark" }];
});
