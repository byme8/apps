import type { Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../../checks/app";
import { panelOf } from "../../checks/support/acting";
import { overOf, runOf, subAgent, thought } from "../../checks/support/around";
import { newThread } from "../../checks/support/threads";
import { DETAILS, ENTRIES, FOOT, LIST, RUN_FOOT, RUN_HEAD } from "../../pictures/subjects";
import { type Play, scenesFrom, type Shown } from "../../pictures/shown";
import type { Scene } from "../../snapshots";

const EXPORTER = "Find the exporter";
const SHORT = 420;
const CARD_KEY = "Meta+Shift+b";

async function states(page: Page): Promise<void> {
  await say(page, "sub-agents-states");
  await page.getByText("Two sub-agents work until you press Stop.").waitFor();
}

async function asks(page: Page): Promise<void> {
  await say(page, "sub-agents-asks");
  await panelOf(page).waitFor();
}

async function overCard(page: Page): Promise<void> {
  await page.keyboard.press(CARD_KEY);
  await overOf(page).waitFor();
}

async function open(page: Page, name = EXPORTER): Promise<void> {
  await subAgent(page, name).click();
  await runOf(page).getByRole("heading", { name }).waitFor();
}

function opened(before: Play[], name = EXPORTER, ...after: Play[]): Play {
  return async (page) => {
    for (const step of [...before, (at: Page) => open(at, name), ...after]) {
      await step(page);
    }
  };
}

function listedRun(page: Page, name: string): Locator {
  return page.getByRole("treeitem", { name: new RegExp(`^${name}.*, Sub-agent`) });
}

function key(name: string): Play {
  return (page) => page.keyboard.press(name);
}

const answer: Play = async (page) => {
  await runOf(page)
    .getByRole("button", { name: /^Waiting for your permission/ })
    .click();
};

const SHOWN: Record<string, Shown> = {
  "details-sub-agents": { subject: [DETAILS], isWhole: true, play: states, isDarkToo: true },
  "threads-sub-agents": {
    subject: [LIST],
    isWhole: true,
    isDarkToo: true,
    play: async (page) => {
      await states(page);
      await newThread(page);
      await asks(page);
      await listedRun(page, "Compare the totals").click();

      await runOf(page)
        .getByRole("heading", { name: /^Compare the totals/ })
        .waitFor();
    },
  },
  "details-sub-agents-many": {
    subject: [DETAILS],
    play: async (page) => {
      await say(page, "sub-agents-many");
      await page.getByText("8 sub-agents work until you press Stop.").waitFor();
    },
  },
  "messages-sub-agents": {
    subject: [ENTRIES, DETAILS],
    play: async (page) => {
      await states(page);
      await page.getByRole("button", { name: "Stop", exact: true }).click();
      await thought(page);
    },
  },
  "sub-agent-hover": {
    subject: [DETAILS],
    isDarkToo: true,
    play: async (page) => {
      await states(page);
      await subAgent(page, EXPORTER).hover();
    },
  },
  "sub-agent-open": { subject: [RUN_HEAD, ENTRIES], play: opened([states]), isDarkToo: true },
  "sub-agent-task": {
    subject: [RUN_HEAD, ENTRIES],
    play: opened([states], EXPORTER, key("Home")),
    isDarkToo: true,
  },
  "sub-agent-failed": {
    subject: [RUN_HEAD, ENTRIES],
    play: opened([states], "Run the tests of the exporter"),
  },
  "sub-agent-stopped": {
    subject: [RUN_HEAD, ENTRIES],
    play: opened([states], "Write the notes of the release"),
  },
  "sub-agent-asks": {
    subject: [RUN_HEAD, ENTRIES, RUN_FOOT],
    height: SHORT,
    play: opened([asks]),
    isDarkToo: true,
  },
  "sub-agent-answer": { subject: [FOOT], play: opened([asks], EXPORTER, answer) },
  "sub-agent-back": {
    subject: [ENTRIES, FOOT, DETAILS],
    height: SHORT,
    play: opened([states], EXPORTER, key("Escape")),
  },
  "sub-agent-small": {
    subject: [RUN_HEAD, ENTRIES, RUN_FOOT],
    play: opened([states, overCard]),
    isSmallest: true,
    isDarkToo: true,
  },
  "sub-agent-asks-small": {
    subject: [RUN_HEAD, ENTRIES, RUN_FOOT],
    play: opened([asks, overCard]),
    isSmallest: true,
  },
  "details-over": {
    subject: [DETAILS],
    isSmallest: true,
    isDarkToo: true,
    play: async (page) => {
      await states(page);
      await overCard(page);
    },
  },
};

export const scenes: Scene[] = scenesFrom(SHOWN);
