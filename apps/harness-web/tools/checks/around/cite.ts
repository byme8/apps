import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { settle } from "../support/acting";
import {
  cite,
  citedIn,
  citeLine,
  edited,
  is,
  sentTo,
  stackOf,
  thought,
  WIDE,
} from "../support/around";
import { type Case, playAll } from "../support/cases";
import { inRoom, messageOf, newThread, openThread, withPage } from "../support/threads";

const REPLY = "Done. The list no longer jumps after a resize.";
const THOUGHT = "I clear both in the same place, so that they cannot differ again.";
const LINE = "        self.width = width;";

function sentIn(folder: string): string {
  return [
    "**Citation 1**, from a reply of Fake agent:",
    `> ${REPLY}`,
    "Why?\nReally",
    `**Citation 2**, from \`${folder}/src/list/scroll.rs\`, line 27:`,
    `\`\`\`\n${LINE}\n\`\`\``,
    "And this",
    "**Message:**",
    "context",
  ].join("\n\n");
}

function send(page: Page): Promise<void> {
  return page.getByRole("button", { name: "Send", exact: true }).click();
}

async function together(page: Page, { room }: App): Promise<string[]> {
  await edited(page);
  await cite(page, REPLY, "Why?");
  await citeLine(page, "self.width = width;");
  await messageOf(page).fill("context");

  const first = page.getByRole("textbox", { name: "Comment on Reply" });
  const second = page.getByRole("textbox", { name: /^Comment on .*scroll\.rs:27$/ });

  await first.press("Meta+ArrowDown");
  await first.press("Shift+Enter");
  await first.pressSequentially("Really");
  await second.pressSequentially("And this");
  await send(page);
  await stackOf(page).waitFor({ state: "detached" });
  await untilIdle(page, "I got no context.");

  const sent = page.locator('[data-kind="text"]').filter({ has: page.getByText("Really") });

  return [
    ...(await is("the text the agent gets", () => sentTo(room).at(-1), sentIn(room.folder))),
    ...(await is("the sent message", () => citedIn(sent), [
      "Citation 1, Reply",
      "Citation 2, scroll.rs:27",
    ])),
  ];
}

async function alone(page: Page, { room }: App): Promise<string[]> {
  await thought(page);
  await cite(page, THOUGHT);
  await cite(page, "The list and the cache of its rows", "Which?");
  await page.getByRole("button", { name: "Remove citation 2" }).click();

  const faults = await is("one is left", () => citedIn(stackOf(page)), ["Citation 1, Reply"]);

  await send(page);
  await untilIdle(page, "I am a fake agent");

  const wanted = `**Citation 1**, from a reply of Fake agent:\n\n> ${THOUGHT}`;

  return [...faults, ...(await is("without a message", () => sentTo(room).at(-1), wanted))];
}

async function perThread(page: Page): Promise<string[]> {
  await thought(page);
  await cite(page, THOUGHT, "Why?");
  await newThread(page);

  const faults = await is("in another thread", () => stackOf(page).count(), 0);

  await openThread(page, "Think");

  return [...faults, ...(await asLeft(page)), ...(await newest(page))];
}

async function newest(page: Page): Promise<string[]> {
  await page.getByRole("textbox", { name: "Comment on Reply" }).press("Meta+ArrowDown");
  await page.keyboard.type("!");
  await page.reload();
  await stackOf(page).waitFor();

  return is("a comment typed before a reload", () => commentIn(page), "Why?!");
}

function commentIn(page: Page): Promise<string> {
  return page.getByRole("textbox", { name: "Comment on Reply" }).inputValue();
}

function asLeft(page: Page): Promise<string[]> {
  return is("the comment in its thread", () => commentIn(page), "Why?");
}

async function overRestart(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const start = { room, look: WIDE };

    const first = await withPage(browser, start, async (page) => {
      await thought(page);
      await cite(page, THOUGHT, "Why?");
      await page.getByRole("textbox", { name: "Comment on Reply" }).press("Meta+ArrowDown");
      await page.keyboard.type(" Again");
      await settle(page);

      return [];
    });

    const second = await withPage(browser, { ...start, folder: null }, async (page) => {
      await stackOf(page).waitFor();

      const faults = await is("the comment", () => commentIn(page), "Why? Again");

      await settle(page);

      return [...faults, ...(await is("nothing was sent", () => sentTo(room), ["think"]))];
    });

    return [...first, ...second];
  });
}

async function inTurn(page: Page): Promise<string[]> {
  await thought(page);
  await say(page, "permissions");
  await page.getByText("Allow this change?").waitFor();
  await cite(page, THOUGHT, "Why?");

  return is(
    "Queue goes with a citation alone",
    () => {
      return page.getByRole("button", { name: "Queue", exact: true }).isEnabled();
    },
    true,
  );
}

const CASES: Case[] = [
  { name: "a reply and a line of a diff", look: WIDE, play: together },
  { name: "a citation alone", look: WIDE, play: alone },
  { name: "each thread has its own", look: WIDE, play: perThread },
  { name: "while the agent works", look: WIDE, play: inTurn },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const kept = await overRestart(browser);

  return [...played, ...kept.map((fault) => `over a restart: ${fault}`)];
}
