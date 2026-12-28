import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, type Start, untilIdle } from "../app";
import { is, pickModel, sentTo, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { messageOf } from "../support/threads";

const FILLER = "The rows keep their heights until the window changes its width. ".repeat(560);
const MATTERS = ["Login page", "Rounding of the prices"];
const ENTRIES = 6;
const FINDING = `Finding the topics of ${ENTRIES} earlier entries`;

const NOTE = new RegExp(
  `^Sent ${ENTRIES} earlier entries of this conversation to Second fake agent, `,
);

const FAILED = "The topics were not found: The fake small model failed, as it was asked to.";

function starting(small: string): { start: Start; look: typeof WIDE } {
  return {
    start: { env: { HARNESS_FAKE_SECOND: "ready", HARNESS_FAKE_SMALL: small } },
    look: WIDE,
  };
}

async function longTalk(page: Page): Promise<void> {
  for (const matter of MATTERS) {
    await say(page, `Topic: ${matter}\n${FILLER}\nthink`);
    await untilIdle(page, "I clear both in the same place");
  }

  await pickModel(page, "Default model");
}

async function stopped(page: Page, { room }: App): Promise<string[]> {
  await longTalk(page);
  await messageOf(page).fill("Which column?");
  await page.getByRole("button", { name: "Send", exact: true }).click();
  await page.getByText(FINDING).waitFor();

  const line = "Preparing the conversation for Second fake agent";
  const faults = await is("the line under the box", () => page.getByText(line).count(), 1);

  await page.getByRole("button", { name: "Stop", exact: true }).click();

  return [
    ...faults,
    ...(await is("it comes back", () => messageOf(page).inputValue(), "Which column?")),
    ...(await is("nothing is prepared", () => page.getByText(FINDING).count(), 0)),
    ...(await is("the agent got nothing", () => sentTo(room, "second").length, 0)),
  ];
}

async function found(page: Page): Promise<string[]> {
  await longTalk(page);
  await say(page, "Which column?\nthink");
  await page.getByText(/^Sent \d/).waitFor();
  await untilIdle(page, "I clear both in the same place");

  const note = page.locator("[data-entry]").getByRole("button", { name: NOTE });
  const conversation = page.getByTestId("conversation");

  await note.click();

  const has = (words: string | RegExp) => () => conversation.getByText(words).first().isVisible();

  return [
    ...(await is("it opens", () => note.getAttribute("aria-expanded"), "true")),
    ...(await is("a topic", has("Login page"), true)),
    ...(await is("its entries", has(/^Entries 1 to \d+ · /), true)),
    ...(await is(
      "who wrote them",
      has("The compacted texts were written by a small model."),
      true,
    )),
  ];
}

async function failed(page: Page, { room }: App): Promise<string[]> {
  await longTalk(page);
  await say(page, "Which column?\nthink");
  await page.getByText(/^Sent \d/).waitFor();
  await untilIdle(page, "I clear both in the same place");

  return [
    ...(await is("the note says why", () => page.getByText(FAILED).count(), 1)),
    ...(await is("the message went", () => sentTo(room, "second"), ["Which column?\nthink"])),
  ];
}

const CASES: Case[] = [
  { name: "stopped", ...starting("never"), play: stopped },
  { name: "found", ...starting("answer"), play: found },
  { name: "not found", ...starting("fail"), play: failed },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
