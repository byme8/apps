import type { Page } from "../../web/node_modules/@playwright/test";
import { say, type Start, untilIdle } from "../checks/app";
import { panelOf } from "../checks/support/acting";
import {
  cite,
  citeLine,
  edited,
  openOptions,
  pickModel,
  select,
  SECOND,
  showAgent,
  stackOf,
} from "../checks/support/around";
import { messageOf } from "../checks/support/threads";
import { ENTRIES, FOOT, LAST_ENTRY, MESSAGE_BOX } from "../pictures/subjects";
import { type Play, scenesFrom, type Shown } from "../pictures/shown";
import { scrollToEnd } from "../pictures/scrolling";
import type { Scene } from "../snapshots";

const COMPACTED = 'aside[aria-label="Compacted context"] :is(header, .markdown)';
const CITING = '[data-entry] :has(> [aria-label="Citations"])';
const FORKED = '[data-entry]:has([data-divider="fork"])';
const CONTEXT = '[data-entry][data-kind="context"] > *';
const FILLER = "The rows keep their heights until the window changes its width. ".repeat(560);

const cited: Play = async (page) => {
  await edited(page);
  await cite(page, "Done. The list no longer jumps after a resize.", "Which test shows it?");
  await citeLine(page, "self.width = width;", "Why here?");
  await scrollToEnd(page);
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

  await pickModel(page, "Second Wide");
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
  citations: { subject: [MESSAGE_BOX], play: cited, isDarkToo: true },
  "cite-field": { subject: [LAST_ENTRY], play: asking, isDarkToo: true },
  fork: {
    subject: [FORKED, CITING],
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
  compacting: { subject: [ENTRIES], play: compacted, isDarkToo: true },
  "compacting-open": { subject: [ENTRIES, COMPACTED], play: compactionOpen, isDarkToo: true },
  "compacting-open-smallest": { subject: [COMPACTED], play: compactionOpen, isSmallest: true },
  "cite-field-smallest": { subject: [LAST_ENTRY], play: asking, isSmallest: true },
  "citations-smallest": { subject: [MESSAGE_BOX], play: cited, isSmallest: true },
  "citations-sent": {
    subject: [CITING],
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
    subject: [FOOT],
    start: SECOND,
    isDarkToo: true,
    play: async (page) => {
      await say(page, "permissions");
      await panelOf(page).waitFor();
      await showAgent(await openOptions(page), "Second fake agent");
    },
  },
  "topics-working": {
    subject: [ENTRIES],
    start: small("never"),
    isDarkToo: true,
    play: async (page) => {
      await longTalk(page);
      await messageOf(page).fill("Which column does the list sort by first?");
      await page.getByRole("button", { name: "Send", exact: true }).click();
      await page.getByText(/^Finding the topics/).waitFor();
    },
  },
  "topics-note": { subject: [CONTEXT], start: small("answer"), play: topicsFound, isDarkToo: true },
  "topics-open": {
    subject: [CONTEXT],
    start: small("answer"),
    isDarkToo: true,
    play: async (page) => {
      await topicsFound(page);
      await page.getByRole("button", { name: /^Sent \d/ }).click();
    },
  },
};

export const scenes: Scene[] = scenesFrom(SHOWN);
