import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { type App, say } from "../app";
import { type Case, playAll } from "../support/cases";
import { pageOf } from "../support/windows";
import { differs } from "../support/together/acting";
import { answered, overRestart, PLAN, tellAll, untilResting } from "../support/together/real";
import { newThread, openThread, threadRow, untilOpen } from "../support/threads";

const SECOND = { HARNESS_FAKE_SECOND: "ready" };
const SLOW = { HARNESS_FAKE_OPEN_MS: "4000" };
const LOGIN = "Fix the login page";
const LACKS_AUTO = "Auto, the mode of this thread, is not offered there, so no thread was started.";
const NEEDS_A_MODE = "Second fake agent needs a mode: Ask first, Edit freely.";
const HELD = "Exporter, Fake agent, Message";

async function untilMode(page: Page, name: string): Promise<void> {
  const mode = page.getByRole("button", { name: `Mode: ${name}`, exact: true });

  await page.getByRole("button", { name: /^Options: / }).click();
  await mode.waitFor();
  await page.keyboard.press("Escape");
  await mode.waitFor({ state: "hidden" });
}

async function inMode(page: Page, name: string): Promise<void> {
  await page.getByRole("button", { name: /^Options: / }).click();
  await page.getByRole("button", { name: /^Mode: / }).click();
  await page.getByRole("menuitemradio", { name }).click();
  await page.keyboard.press("Escape");
  await untilMode(page, name);
}

async function openStarted(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Started “Exporter”, done" }).click();
  await untilOpen(page, "Exporter");
}

async function takesTheMode(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await inMode(page, "Plan");
  await say(page, "start-thread");
  await openStarted(page);
  await untilMode(page, "Plan");

  return [];
}

async function refusedWith(page: Page, scenario: string, why: string): Promise<string[]> {
  await say(page, scenario);
  await page.getByRole("button", { name: /^Start a thread “Exporter”/ }).click();
  await page.getByText(why).waitFor();

  return differs("the started threads", await threadRow(page, "Exporter").count(), 0);
}

async function lacksTheMode(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await inMode(page, "Auto");

  return refusedWith(page, "start-small", LACKS_AUTO);
}

async function ofTheSettings(page: Page, app: App, browser: Browser): Promise<string[]> {
  await page.getByRole("button", { name: "Settings", exact: true }).first().click();

  const { page: settings, faults, close } = await pageOf(browser, app, "settings");

  await settings.getByRole("combobox", { name: /^Permission mode for Second fake agent/ }).click();
  await settings.getByRole("option", { name: "Edit freely", exact: true }).click();
  await settings.getByRole("combobox", { name: /Second fake agent: Edit freely$/ }).waitFor();
  await close();
  await answered(page, PLAN);
  await say(page, "start-other-default");
  await openStarted(page);
  await page.getByRole("button", { name: "Options: Second Wide Normal", exact: true }).waitFor();
  await untilMode(page, "Edit freely");

  return faults;
}

async function needsAMode(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await inMode(page, "Auto");

  return refusedWith(page, "start-other-default", NEEDS_A_MODE);
}

async function cannotStart(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-signed-out`);
  await threadRow(page, "Exporter, Fake agent, Failed").waitFor();
  await openStarted(page);

  await page
    .getByText(/signed? in/i)
    .first()
    .waitFor();

  return [];
}

async function isStopped(page: Page): Promise<string[]> {
  await answered(page, PLAN);
  await newThread(page);
  await say(page, `${LOGIN}\nsteps slow`);
  await threadRow(page, `${LOGIN}, Fake agent, Working`).waitFor();
  await openThread(page, PLAN);
  await say(page, "stop-other");
  await page.getByText("Stopped “Fix the login page”").first().waitFor();
  await openThread(page, LOGIN);
  await page.getByText(`Stopped by the agent of “${PLAN}”`, { exact: true }).waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });

  return [];
}

async function startsLate(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-thread`);
  await threadRow(page, "Exporter, ").waitFor();

  return [];
}

async function waitsInIt(page: Page): Promise<string[]> {
  await threadRow(page, HELD).waitFor();
  await openThread(page, "Exporter");
  await page.getByText(`From “${PLAN}”`).waitFor();

  const isMarked = (await threadRow(page, HELD).count()) === 1;

  await page.getByRole("button", { name: "Send next", exact: true }).click();
  await threadRow(page, HELD).waitFor({ state: "detached" });
  await untilResting(page);
  await page.getByText(`From “${PLAN}”`).waitFor({ state: "detached" });
  await page.getByRole("button", { name: `Open the thread “${PLAN}”` }).waitFor();

  return differs("the mark of the open one", isMarked, true);
}

const CASES: Case[] = [
  { name: "the mode of its creator", play: takesTheMode },
  { name: "a mode its model lacks", play: lacksTheMode },
  { name: "another agent without a mode", start: { env: SECOND }, play: needsAMode },
  { name: "an agent that cannot start", play: cannotStart },
  { name: "stopped by another agent", play: isStopped },
];

function overTheEnd(browser: Browser): Promise<string[]> {
  return overRestart(browser, { before: startsLate, after: waitsInIt, env: SLOW });
}

export const engines = [webkit];

export async function check(browser: Browser): Promise<string[]> {
  const chosen: Case = {
    name: "the default mode of the settings",
    start: { env: SECOND },
    play: (page, app) => ofTheSettings(page, app, browser),
  };

  const played = await playAll(browser, [...CASES, chosen]);
  const kept = await tellAll(browser, [{ name: "over a restart", play: overTheEnd }]);

  return [...played, ...kept];
}
