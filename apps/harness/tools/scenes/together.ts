import type { Page } from "../../web/node_modules/@playwright/test";
import { type Look, say } from "../checks/app";
import { settle, untilFocused } from "../checks/support/acting";
import { choose, dragOver, goTo, rowNamed, SMALLEST } from "../checks/support/together/acting";
import {
  buildTree,
  dialogOf,
  PLAN,
  SETTLE,
  showSettled,
  untilHeld,
  untilResting,
} from "../checks/support/together/real";
import { newThread, openThread, threadRow } from "../checks/support/threads";
import type { Scene } from "../snapshots";

type Play = (page: Page) => Promise<void>;
type Drawn = { play: Play; look?: Look; isDarkToo?: boolean };

const LOGIN = "Fix the login page";
const GOAL = "Goal: **no new dependencies**\n- Ask before a release.";
const TIP_MS = 900;

async function tree(page: Page): Promise<void> {
  await buildTree(page);
  await newThread(page);
  await say(page, `${LOGIN}\nthink`);
  await untilResting(page);
  await openThread(page, PLAN);
}

function after(act: Play): Play {
  return async (page) => {
    await tree(page);
    await act(page);
    await settle(page);
  };
}

async function notes(page: Page, text: string): Promise<void> {
  await choose(page, "Release", "Notes…");
  await page.keyboard.insertText(text);
}

async function saveNotes(page: Page): Promise<void> {
  await notes(page, GOAL);
  await page.keyboard.press("ControlOrMeta+Enter");
  await dialogOf(page).waitFor({ state: "hidden" });
}

async function settleTwo(page: Page): Promise<void> {
  for (const [at, title] of ["Columns", "Round the prices"].entries()) {
    await goTo(page, title);
    await page.keyboard.press(SETTLE);
    await untilHeld(page, at + 1);
  }
}

const DRAWN: Record<string, Drawn> = {
  "together-tree": { play: tree, isDarkToo: true },
  "tree-drag": {
    isDarkToo: true,
    play: after((page) => dragOver(page, rowNamed(page, "Exporter"), rowNamed(page, "Checkout"))),
  },
  "tree-menu": { isDarkToo: true, play: after((page) => choose(page, "Exporter", "Move to")) },
  "tree-move-under": { isDarkToo: true, play: after((page) => choose(page, LOGIN, "Move under…")) },
  "tree-draft": { play: after((page) => choose(page, "Exporter", "New thread under this one")) },
  "tree-remove": { isDarkToo: true, play: after((page) => choose(page, "Exporter", "Remove…")) },
  "groups-menu": { play: after((page) => choose(page, "Release")) },
  "groups-drag": {
    play: after((page) => dragOver(page, rowNamed(page, "Release"), rowNamed(page, "Checkout"))),
  },
  "groups-name-taken": {
    isDarkToo: true,
    play: after(async (page) => {
      await page.getByRole("button", { name: "New group", exact: true }).click();
      await untilFocused(page, "Name");
      await page.keyboard.type("Release");
      await page.keyboard.press("Enter");
      await dialogOf(page).getByRole("alert").waitFor();
    }),
  },
  "notes-editor": { isDarkToo: true, play: after((page) => notes(page, GOAL)) },
  "notes-editor-small": {
    look: SMALLEST,
    play: async (page) => {
      await say(page, `${PLAN}\ntree-build`);
      await page.getByText("Used 3 tools").waitFor();
      await page.getByRole("button", { name: "Threads", exact: true }).click();
      await notes(page, GOAL);
    },
  },
  "notes-too-long": { play: after((page) => notes(page, "n".repeat(16_001))) },
  "notes-unsaved": {
    isDarkToo: true,
    play: after(async (page) => {
      await notes(page, GOAL);
      await page.keyboard.press("Escape");
    }),
  },
  "notes-theirs": {
    isDarkToo: true,
    play: after(async (page) => {
      await say(page, "notes-later real");
      await notes(page, "Mine");
      await page.getByRole("document", { name: "Their notes" }).waitFor();
    }),
  },
  "notes-opened": {
    isDarkToo: true,
    play: after(async (page) => {
      await saveNotes(page);
      await say(page, "think");
      await page.getByRole("button", { name: /^Sent the notes/ }).click();
      await untilResting(page);
    }),
  },
  "settled-button": {
    isDarkToo: true,
    play: after(async (page) => {
      await settleTwo(page);
      await rowNamed(page, "Widths").hover();
      await page.waitForTimeout(TIP_MS);
    }),
  },
  "settled-ask": { isDarkToo: true, play: after((page) => choose(page, "Exporter", "Settle…")) },
  "settled-ask-small": {
    look: SMALLEST,
    play: async (page) => {
      await say(page, `${PLAN}\ntree-build`);
      await page.getByText("Used 3 tools").waitFor();
      await page.getByRole("button", { name: "Threads", exact: true }).click();
      await choose(page, PLAN, "Settle…");
    },
  },
  "settled-view": {
    isDarkToo: true,
    play: after(async (page) => {
      await settleTwo(page);
      await showSettled(page);
      await rowNamed(page, "Columns").hover();
    }),
  },
  "messages-woken": {
    isDarkToo: true,
    play: async (page) => {
      await say(page, `${PLAN}\nstart-answering`);

      const heading = page.getByRole("button", { name: "Open the thread “Exporter”" });

      await heading.waitFor();
      await untilResting(page);
      await page.locator("[data-entry]").last().hover();
      await page.mouse.wheel(0, -100_000);
    },
  },
  "messages-halted": {
    isDarkToo: true,
    play: async (page) => {
      await say(page, `${PLAN}\nstart-late`);
      await threadRow(page, "Exporter, Fake agent, Permission").waitFor();
      await untilResting(page);
      await say(page, "steps slow");
      await page.getByRole("button", { name: "Stop", exact: true }).click();
      await openThread(page, "Exporter");
      await settle(page);
      await page.getByRole("button", { name: "Yes", exact: true }).click();
      await threadRow(page, `${PLAN}, Fake agent, Message`).waitFor();
      await openThread(page, PLAN);
    },
  },
};

export const scenes: Scene[] = Object.entries(DRAWN).flatMap(([name, { isDarkToo, ...drawn }]) => {
  const light: Scene = { name, appearance: "light", ...drawn };

  return isDarkToo ? [light, { ...light, name: `${name}-dark`, appearance: "dark" }] : [light];
});
