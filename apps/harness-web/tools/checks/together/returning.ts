import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { choose, differs, goTo, rowNamed } from "../support/together/acting";
import {
  answered,
  HELP,
  PLAN,
  SETTLE,
  showSettled,
  showThreads,
  untilHeld,
  untilRows,
} from "../support/together/real";
import { newThread, openThread, threadRow, untilOpen } from "../support/threads";

const LOGIN = "Fix the login page";
const FOLDER = "1 harness-demo";
const NONE = "Settled, no threads";

async function untilBack(page: Page): Promise<void> {
  await page.getByRole("button", { name: NONE, exact: true }).waitFor();
}

async function byTheUser(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await newThread(page);
  await answered(page, LOGIN);
  await goTo(page, PLAN);
  await page.keyboard.press(SETTLE);
  await untilHeld(page, 1);
  await showSettled(page);
  await rowNamed(page, PLAN).click();
  await page.getByRole("button", { name: `Actions for “${PLAN}”` }).waitFor();
  await page.getByText(HELP).last().waitFor();
  await settle(page);

  const isKept = (await page.getByRole("treeitem").count()) === 1;

  await say(page, "Once more\nunknown");
  await page.getByText("Nothing is settled.").waitFor();
  await showThreads(page);

  return [
    ...differs("still settled after a look", isKept, true),
    ...(await untilRows(page, `${FOLDER} | 2 ${PLAN} | 2 ${LOGIN}`)),
  ];
}

async function givesWay(page: Page): Promise<string[]> {
  for (const title of ["A", "B", "C"]) {
    await answered(page, title);
    await newThread(page);
  }

  await openThread(page, "A");
  await openThread(page, "B");
  await choose(page, "B", "Settle");
  await untilHeld(page, 1);
  await untilOpen(page, "A");
  await say(page, "settle-self");
  await untilHeld(page, 2);

  await page
    .getByRole("button", { name: /^Settle/ })
    .last()
    .waitFor();

  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await settle(page);

  return differs(
    "the thread its own agent settled stays open",
    await page.getByRole("button", { name: "Actions for “A”" }).count(),
    1,
  );
}

function byItsAgent(message: string, mark: string): (page: Page) => Promise<string[]> {
  return async (page) => {
    await say(page, `${PLAN}\n${message}`);

    await threadRow(page, `${PLAN}, Fake agent, ${mark}`)
      .or(threadRow(page, PLAN).and(page.locator('[aria-selected="true"]')))
      .first()
      .waitFor();

    await page.getByRole("button", { name: "Settle this thread, done" }).waitFor();
    await untilBack(page);

    return untilRows(page, `${FOLDER} | 2 ${PLAN}`);
  };
}

async function byAnother(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await newThread(page);
  await answered(page, LOGIN);
  await openThread(page, PLAN);
  await say(page, "settle-other");
  await untilHeld(page, 1);

  const without = await untilRows(page, `${FOLDER} | 2 ${PLAN}`, "after settling");

  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await say(page, "write-other");
  await untilBack(page);
  await threadRow(page, `${LOGIN}, Fake agent, Finished`).waitFor();
  await openThread(page, LOGIN);
  await untilIdle(page, "Please look at the login page");
  await page.getByRole("button", { name: `Open the thread “${PLAN}”` }).waitFor();

  return without;
}

async function removed(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await newThread(page);
  await answered(page, LOGIN);
  await choose(page, PLAN, "Settle");
  await untilHeld(page, 1);
  await showSettled(page);
  await choose(page, PLAN, "Remove");
  await page.getByText("Nothing is settled.").waitFor();
  await showThreads(page);

  return untilRows(page, `${FOLDER} | 2 ${LOGIN}`);
}

const CASES: Case[] = [
  { name: "a settled one is removed", play: removed },
  { name: "a message of the user", play: byTheUser },
  { name: "the open thread gives way", play: givesWay },
  { name: "a question of its agent", play: byItsAgent("settle-ask", "Permission") },
  { name: "a failure of its agent", play: byItsAgent("settle-fail", "Failed") },
  { name: "a message of another agent", play: byAnother },
];

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
