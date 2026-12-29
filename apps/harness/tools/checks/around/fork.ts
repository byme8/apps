import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { panelOf } from "../support/acting";
import { citedIn, is, select, sentTo, thought, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { messageOf, openThread, threadRow, untilOpen } from "../support/threads";

const THOUGHT = "I clear both in the same place, so that they cannot differ again.";
const ASKED = `**Citation 1**, from a reply of Fake agent:\n\n> ${THOUGHT}\n\nWhy both?`;
const FORKED = "Forked from \u201CThink\u201D";

async function ask(page: Page, way: "button" | "keys"): Promise<string[]> {
  await select(page, THOUGHT);
  await page.getByRole("button", { name: "Cite", exact: true }).click();

  const field = page.getByRole("textbox", { name: "Comment", exact: true });
  const fork = page.getByRole("button", { name: "Ask in a fork" });
  const faults = await is("without a question", () => fork.isDisabled(), true);

  await field.press("ControlOrMeta+Enter");
  faults.push(...(await is("the field without a question", () => field.isVisible(), true)));
  await field.pressSequentially("Why both?");
  await (way === "keys" ? field.press("ControlOrMeta+Enter") : fork.click());
  await untilOpen(page, "Why both?");

  return faults;
}

async function idle(page: Page, { room }: App): Promise<string[]> {
  await thought(page);
  await messageOf(page).fill("half a message");

  const faults = await ask(page, "button");

  await page.getByText(FORKED).waitFor();
  await untilIdle(page, "I am a fake agent");

  faults.push(
    ...(await is("what the copied session was asked", () => sentTo(room).sort(), [
      ASKED,
      "think",
      "think",
    ])),
    ...(await is("the question", () => citedIn(page), ["Citation 1, Reply"])),
    ...(await is("the thread before it", () => page.getByText(THOUGHT).count(), 2)),
  );

  await openThread(page, "Think");

  return [
    ...faults,
    ...(await is("the message box", () => messageOf(page).inputValue(), "half a message")),
    ...(await is("the thread itself", () => page.getByText(FORKED).count(), 0)),
  ];
}

async function working(page: Page): Promise<string[]> {
  await thought(page);
  await say(page, "permissions");
  await panelOf(page).waitFor();

  const faults = await ask(page, "keys");

  await untilIdle(page, "I am a fake agent");
  faults.push(...(await is("no question of the thread", () => panelOf(page).count(), 0)));
  await openThread(page, "Think");
  await panelOf(page).waitFor();

  return [
    ...faults,
    ...(await is("the fork in the list", () => threadRow(page, "Why both?").count(), 1)),
  ];
}

const CASES: Case[] = [
  { name: "a fork of a thread that rests", look: WIDE, play: idle },
  { name: "a fork while the agent works", look: WIDE, play: working },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
