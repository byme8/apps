import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, type Start, untilIdle } from "../app";
import { settle, untilFocused } from "../support/acting";
import { cardOf, is, QUIET, runOf, subAgent, thought, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { inRoom, newThread, openThread, same, withPage } from "../support/threads";

const EXPORTER = "Find the exporter";
const REAL: Start = { speed: "real" };
const WORKING = "A sub-agent looks for the exporter. I tell you what it finds.";
const FOUND = "The sub-agent found the exporter.";
const UNTIL_STOP = "Two sub-agents work until you press Stop.";

const ORDER = [
  "Find the exporter, working",
  "Compare the totals of every table with the ones of the last release, working",
  "Count the columns of the table, done",
  "Run the tests of the exporter, failed",
  "Write the notes of the release, stopped",
];

function said(page: Page, words: string | RegExp): () => Promise<boolean> {
  return () => runOf(page).getByText(words).first().isVisible();
}

async function open(page: Page, name: string): Promise<void> {
  await subAgent(page, name).click();
  await runOf(page).getByRole("heading", { name }).waitFor();
}

async function back(page: Page): Promise<void> {
  await page.keyboard.press("Escape");
  await runOf(page).waitFor({ state: "detached" });
}

async function named(page: Page): Promise<string[]> {
  const rows = await cardOf(page).locator("[data-sub-agent]").all();
  const names = rows.map(async (row) => (await row.getAttribute("aria-label")) ?? "");

  return (await Promise.all(names)).map((name) => name.split(", ").slice(0, 2).join(", "));
}

async function states(page: Page): Promise<string[]> {
  await say(page, "sub-agents-states");
  await page.getByText(UNTIL_STOP).waitFor();

  const faults = await is("the list", () => named(page), ORDER);

  await open(page, "Run the tests of the exporter");

  faults.push(
    ...(await is(
      "the failed one",
      said(page, /^Failed · 3m 12s · 18k tokens · test-runner$/),
      true,
    )),
    ...(await is("what it wrote", said(page, "The tests did not start"), true)),
    ...(await is("its foot", said(page, QUIET), true)),
  );

  await open(page, "Write the notes of the release");
  faults.push(...(await is("the stopped one", said(page, /^Stopped · 8s · 9k tokens/), true)));
  faults.push(...(await is("what it left", said(page, "Not finished"), true)));
  await open(page, EXPORTER);

  faults.push(
    ...(await is("its tool runs", () => runOf(page).getByText("Not finished").count(), 0)),
    ...(await is("its task", said(page, "Find the exporter. Say where it is"), true)),
    ...(await is("its tools", said(page, "Searched 3 times and read 1 file"), true)),
    ...(await is("one that works", said(page, "cargo test exporter"), true)),
  );

  await runOf(page).getByRole("button", { name: "Back to the thread" }).click();
  await untilFocused(page, "Message");
  await page.getByRole("button", { name: "Stop", exact: true }).click();

  return [
    ...faults,
    ...(await is("after Stop", async () => (await named(page))[0], "Find the exporter, stopped")),
  ];
}

async function live(page: Page): Promise<string[]> {
  await say(page, "sub-agents");
  await page.getByText(WORKING).waitFor({ timeout: 30_000 });
  await open(page, EXPORTER);

  const faults = await is("at work", said(page, /^Working · 2h/), true);

  await runOf(page).getByText("Read src/exporter/rows.rs").waitFor();
  await runOf(page).getByText("Writes the whole table").waitFor({ timeout: 20_000 });

  faults.push(
    ...(await is("ended while it is open", said(page, /^Done · 2h/), true)),
    ...(await is("its foot", said(page, QUIET), true)),
    ...(await is("the view has the focus", () => hasView(page), true)),
  );

  await back(page);
  await untilFocused(page, "Message");
  await untilIdle(page, FOUND);

  return faults;
}

function hasView(page: Page): Promise<boolean> {
  return runOf(page).evaluate((view) => view === document.activeElement);
}

async function stoppedWhileOpen(page: Page): Promise<string[]> {
  await say(page, "sub-agents-states");
  await page.getByText(UNTIL_STOP).waitFor();
  await open(page, EXPORTER);
  await newThread(page);

  const faults = await is("another thread leaves it", () => runOf(page).count(), 0);

  await openThread(page, "Sub-agents-states");
  faults.push(...(await is("the thread comes back", () => runOf(page).count(), 0)));
  await open(page, EXPORTER);

  return faults;
}

async function asks(page: Page): Promise<string[]> {
  await say(page, "sub-agents-asks");
  await page.getByRole("button", { name: "Yes", exact: true }).waitFor();
  await open(page, EXPORTER);

  await runOf(page)
    .getByRole("button", { name: "Waiting for your permission. Answer it in the thread." })
    .click();

  await runOf(page).waitFor({ state: "detached" });
  await settle(page);
  await page.getByRole("button", { name: "Yes", exact: true }).click();
  await untilIdle(page, "The sub-agent is done with the exporter.");
  await open(page, EXPORTER);

  return [
    ...(await is("it went on", said(page, "Both tests of the exporter pass."), true)),
    ...(await is("nothing is asked", said(page, QUIET), true)),
  ];
}

async function keepsPlace(page: Page): Promise<string[]> {
  await say(page, "long");
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await say(page, "sub-agents-states");
  await page.getByText(UNTIL_STOP).waitFor();

  await page.locator('[data-testid="conversation"]').hover();
  await page.mouse.wheel(0, -900);
  await settle(page);

  const before = await firstShown(page);

  await open(page, EXPORTER);
  await back(page);
  await settle(page);

  const now = await firstShown(page);
  const moved = Math.abs(now.top - before.top);

  return same("the first row in view", [now.entry, moved <= 2 || moved], [before.entry, true]);
}

function firstShown(page: Page): Promise<{ entry: string; top: number }> {
  return page.locator('[data-testid="conversation"]').evaluate((view) => {
    const { top: edge } = view.getBoundingClientRect();

    for (const row of view.querySelectorAll<HTMLElement>("[data-entry]")) {
      const { top, bottom } = row.getBoundingClientRect();

      if (bottom > edge + 1) {
        return { entry: row.dataset.entry ?? "", top: Math.round(top) };
      }
    }

    return { entry: "none", top: 0 };
  });
}

async function afterward(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const ended = async (page: Page): Promise<string[]> => {
      await open(page, EXPORTER);

      return is("what it reported", said(page, "Writes the whole table"), true);
    };

    const first = await withPage(browser, { room, look: WIDE }, async (page) => {
      await say(page, "sub-agents");
      await untilIdle(page, FOUND);
      await thought(page);

      return ended(page);
    });

    const second = await withPage(browser, { room, folder: null, look: WIDE }, ended);

    return [...first, ...second];
  });
}

async function many(page: Page, _: App): Promise<string[]> {
  await say(page, "sub-agents-many");
  await page.getByText("8 sub-agents work until you press Stop.").waitFor();

  const list = page.getByRole("list", { name: "Sub-agents" });

  const seen = await list.evaluate((one) => {
    const row = one.querySelector("li")?.getBoundingClientRect().height ?? 1;

    return { rows: one.clientHeight / row, scrolls: one.scrollHeight > one.clientHeight };
  });

  await subAgent(page, "Check part 20 of the table").scrollIntoViewIfNeeded();
  await page.keyboard.press("Tab");

  return [
    ...(await is("rows that show", () => seen.rows > 6 && seen.rows < 7, true)),
    ...(await is("the rest scrolls", () => seen.scrolls, true)),
    ...(await is("counted", () => cardOf(page).getByText("8 working").count(), 1)),
  ];
}

const CASES: Case[] = [
  { name: "every state", look: WIDE, play: states },
  { name: "live, and ends while it is open", start: REAL, look: WIDE, play: live },
  { name: "another thread", look: WIDE, play: stoppedWhileOpen },
  { name: "one that asks", look: WIDE, play: asks },
  { name: "the thread keeps its place", look: WIDE, play: keepsPlace },
  { name: "many", look: WIDE, play: many },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const kept = await afterward(browser);

  return [...played, ...kept.map((fault) => `after a message and a restart: ${fault}`)];
}
