import type { Page } from "../../web/node_modules/@playwright/test";
import { say, type Start, untilIdle } from "../checks/app";
import { panelOf } from "../checks/support/acting";
import {
  cite,
  citeLine,
  edited,
  openOptions,
  overOf,
  pickModel,
  runOf,
  select,
  SECOND,
  SMALLEST,
  stackOf,
  subAgent,
  thought,
} from "../checks/support/around";
import { messageOf } from "../checks/support/threads";
import type { Scene } from "../snapshots";

type Play = (page: Page) => Promise<void>;
type Shown = { play: Play; start?: Start; isSmallest?: boolean; isDarkToo?: boolean };

const EXPORTER = "Find the exporter";
const CARD = { width: 1280, height: 800 };
const FILLER = "The rows keep their heights until the window changes its width. ".repeat(560);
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

function key(name: string): Play {
  return (page) => page.keyboard.press(name);
}

const answer: Play = async (page) => {
  await runOf(page)
    .getByRole("button", { name: /^Waiting for your permission/ })
    .click();
};

const cited: Play = async (page) => {
  await edited(page);
  await cite(page, "Done. The list no longer jumps after a resize.", "Which test shows it?");
  await citeLine(page, "self.width = width;", "Why here?");
};

const asking: Play = async (page) => {
  await edited(page);
  await select(page, "Done. The list no longer jumps after a resize.");
  await page.getByRole("button", { name: "Cite", exact: true }).click();
  await page.getByRole("textbox", { name: "Comment", exact: true }).fill("Which test shows it?");
};

async function longTalk(page: Page): Promise<void> {
  for (const matter of ["Login page", "Rounding of the prices"]) {
    await say(page, `Topic: ${matter}\n${FILLER}\nthink`);
    await untilIdle(page, "I clear both in the same place");
  }

  await pickModel(page, "Default model");
}

const topicsFound: Play = async (page) => {
  await longTalk(page);
  await say(page, "Which column does the list sort by first?\nthink");
  await page.getByText(/^Sent \d/).waitFor();
  await untilIdle(page, "I clear both in the same place");
};

function small(way: string): Start {
  return { env: { HARNESS_FAKE_SECOND: "ready", HARNESS_FAKE_SMALL: way } };
}

async function compacted(page: Page): Promise<void> {
  await say(page, "compacting");
  await untilIdle(page, "I go on with the summary");
}

async function compactionOpen(page: Page): Promise<void> {
  await compacted(page);
  await page.getByRole("button", { name: /^Context compacted/ }).click();
  await page.getByRole("complementary", { name: "Compacted context" }).waitFor();
}

const SHOWN: Record<string, Shown> = {
  "details-sub-agents": { play: states, isDarkToo: true },
  "details-sub-agents-many": {
    play: async (page) => {
      await say(page, "sub-agents-many");
      await page.getByText("8 sub-agents work until you press Stop.").waitFor();
    },
  },
  "messages-sub-agents": {
    play: async (page) => {
      await states(page);
      await page.getByRole("button", { name: "Stop", exact: true }).click();
      await thought(page);
    },
  },
  "sub-agent-hover": {
    isDarkToo: true,
    play: async (page) => {
      await states(page);
      await subAgent(page, EXPORTER).hover();
    },
  },
  "sub-agent-open": { play: opened([states]), isDarkToo: true },
  "sub-agent-task": { play: opened([states], EXPORTER, key("Home")), isDarkToo: true },
  "sub-agent-failed": { play: opened([states], "Run the tests of the exporter") },
  "sub-agent-stopped": { play: opened([states], "Write the notes of the release") },
  "sub-agent-asks": { play: opened([asks]), isDarkToo: true },
  "sub-agent-answer": { play: opened([asks], EXPORTER, answer) },
  "sub-agent-back": { play: opened([states], EXPORTER, key("Escape")) },
  "sub-agent-small": { play: opened([states, overCard]), isSmallest: true, isDarkToo: true },
  "sub-agent-asks-small": { play: opened([asks, overCard]), isSmallest: true },
  "details-over": {
    isSmallest: true,
    isDarkToo: true,
    play: async (page) => {
      await states(page);
      await overCard(page);
    },
  },
  citations: { play: cited, isDarkToo: true },
  "cite-field": { play: asking, isDarkToo: true },
  fork: {
    isDarkToo: true,
    play: async (page) => {
      await asking(page);
      await page.getByRole("button", { name: "Ask in a fork" }).click();
      await untilIdle(page, "I am a fake agent");

      await page
        .locator('[data-divider="fork"]')
        .evaluate((line) => line.scrollIntoView({ block: "center", behavior: "instant" }));
    },
  },
  compacting: { play: compacted, isDarkToo: true },
  "compacting-open": { play: compactionOpen, isDarkToo: true },
  "compacting-open-smallest": { play: compactionOpen, isSmallest: true },
  "cite-field-smallest": { play: asking, isSmallest: true },
  "citations-smallest": { play: cited, isSmallest: true },
  "citations-sent": {
    isDarkToo: true,
    play: async (page) => {
      await cited(page);
      await messageOf(page).fill("think");
      await page.getByRole("button", { name: "Send", exact: true }).click();
      await stackOf(page).waitFor({ state: "detached" });
      await untilIdle(page, "I clear both in the same place");
    },
  },
  "picker-two-busy": {
    start: SECOND,
    isDarkToo: true,
    play: async (page) => {
      await say(page, "permissions");
      await panelOf(page).waitFor();
      await openOptions(page);
    },
  },
  "topics-working": {
    start: small("never"),
    isDarkToo: true,
    play: async (page) => {
      await longTalk(page);
      await messageOf(page).fill("Which column does the list sort by first?");
      await page.getByRole("button", { name: "Send", exact: true }).click();
      await page.getByText(/^Finding the topics/).waitFor();
    },
  },
  "topics-note": { start: small("answer"), play: topicsFound, isDarkToo: true },
  "topics-open": {
    start: small("answer"),
    isDarkToo: true,
    play: async (page) => {
      await topicsFound(page);
      await page.getByRole("button", { name: /^Sent \d/ }).click();
    },
  },
};

function scene(name: string, { play, start, isSmallest }: Shown, isDark: boolean): Scene {
  return {
    name: isDark ? `${name}-dark` : name,
    appearance: isDark ? "dark" : "light",
    ...(start ? { start } : {}),
    look: isSmallest ? SMALLEST : CARD,
    moves: true,
    play,
  };
}

export const scenes: Scene[] = Object.entries(SHOWN).flatMap(([name, shown]) => {
  const both = shown.isDarkToo ? [false, true] : [false];

  return both.map((isDark) => scene(name, shown, isDark));
});
