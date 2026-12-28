import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { Change } from "../../../web/src/link/types";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { standBetween, withChanges } from "../support/between";
import { type Case, playAll } from "../support/cases";
import { newThread, openThread, rowNames, same, untilOpen } from "../support/threads";

const EMPTY = "No messages yet";
const DROPPED = 8;
const COMMAND = "echo step 1";

async function emptyThread(page: Page): Promise<string[]> {
  let phase: "loading" | "ready" = "loading";

  await say(page, "Done\nunknown");
  await untilIdle(page, "I am a fake agent");

  const emptied = (change: Change): Change => {
    if (change.kind === "standing") {
      return { ...change, standing: { ...change.standing, phase } };
    }

    return change.kind === "picture" ? { ...change, entries: [] } : change;
  };

  await standBetween(page, (batch) => withChanges(batch, emptied));
  await untilOpen(page, "Done");
  await settle(page);

  const whileRead = await page.getByText(EMPTY).count();

  phase = "ready";
  await page.reload();
  await page.getByText(EMPTY).waitFor();
  await page.getByText("Send a message to start the conversation.").waitFor();

  return same("the words while it is read", whileRead, 0);
}

async function linkedThread(page: Page): Promise<string[]> {
  await say(page, "Other\nunknown");
  await untilIdle(page, "I am a fake agent");
  await newThread(page);
  await say(page, "Linked\nsteps");
  await page.getByText("That was the last step.").waitFor();

  const row = page.locator('[data-row^="t:"][aria-label^="Other"]');
  const other = Number((await row.getAttribute("data-row"))?.slice(2));

  const linked = (change: Change): Change => {
    if (change.kind !== "picture") {
      return change;
    }

    const entries = change.entries.map((entry) => {
      return entry.row.kind === "tool" ? { ...entry, row: { ...entry.row, thread: other } } : entry;
    });

    return { ...change, entries };
  };

  await standBetween(page, (batch) => withChanges(batch, linked));
  await untilOpen(page, "Linked");
  await page.getByRole("button", { name: /^Ran \d commands/ }).click();

  const call = page.locator("[data-entry]").getByRole("button", { name: COMMAND }).first();
  const state = await call.getAttribute("aria-expanded");

  await call.click();
  await untilOpen(page, "Other");

  return same("the row of a thread unfolds", state, null);
}

async function dropped(page: Page): Promise<string[]> {
  let number = 0;

  await say(page, "First\nunknown");
  await untilIdle(page, "I am a fake agent");

  const between = await standBetween(page, (batch) => {
    number += 1;

    return number === DROPPED ? null : batch;
  });

  await untilOpen(page, "First");
  await newThread(page);
  await say(page, "Second\ntools real");
  await page.getByRole("button", { name: /^Read 1 file, .* fetched 1 page$/ }).waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await openThread(page, "First");
  await openThread(page, "Second");
  await settle(page);

  const again = between.sent.filter(({ kind }) => kind === "again").length;
  const rows = await rowNames(page);
  const entries = await page.locator('[data-testid="conversation"]').innerText();

  await page.reload();
  await untilOpen(page, "Second");
  await settle(page);

  return [
    ...same("full pictures asked for", again, 1),
    ...same("the rows of a fresh page", await rowNames(page), rows),
    ...same(
      "the conversation of a fresh page",
      await page.locator('[data-testid="conversation"]').innerText(),
      entries,
    ),
  ];
}

const CASES: Case[] = [
  { name: "a thread without messages", play: emptyThread },
  { name: "the row of another thread", play: linkedThread },
  { name: "a change is dropped", play: dropped },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
