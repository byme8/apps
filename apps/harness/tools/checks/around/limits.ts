import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, type Start } from "../app";
import { settle, tabTo, untilFocused } from "../support/acting";
import {
  cardOf,
  is,
  openOptions,
  overOf,
  pickModel,
  showAgent,
  SMALLEST,
  thought,
  WIDE,
} from "../support/around";
import { type Case, playAll } from "../support/cases";
import { same } from "../support/threads";
import { view } from "../support/usage/view";

const SOON_MS = 3_000;
const LONG_MS = 20_000;
const IDLE_MS = 3_000;
const WEEK = /^Weekly: 40% left, Resets tomorrow at .+, in 1d 0h, Under pace$/;
const CARD_KEY = "Meta+Shift+b";

const LOW = { session: "18%", tone: "nearly" };
const RED = { session: "8%", tone: "full" };

function groupOf(card: Locator): Locator {
  return card.getByRole("group", { name: "Usage limits" });
}

function row(page: Page, label: string): Locator {
  return groupOf(cardOf(page)).getByRole("button", { name: new RegExp(`^${label}: `) });
}

function shows(page: Page, label: string, left: string): Promise<void> {
  return row(page, label).getByText(left, { exact: true }).waitFor({ timeout: LONG_MS });
}

function isSoon(page: Page, label: string, left: string): Promise<void> {
  return row(page, label).getByText(left, { exact: true }).waitFor({ timeout: SOON_MS });
}

function toneOf(page: Page, label: string): Promise<string | null> {
  return row(page, label).locator("[data-tone]").getAttribute("data-tone");
}

function fake(limits: string, more: Record<string, string> = {}): Start {
  return { env: { HARNESS_FAKE_LIMITS: limits, ...more } };
}

async function followsTheTurn(page: Page): Promise<string[]> {
  await isSoon(page, "Session", "62%");

  const faults = same("the tone at first", await toneOf(page, "Session"), "usual");

  await say(page, "limits");

  for (const { session, tone } of [LOW, RED]) {
    await shows(page, "Session", session);
    faults.push(...same(`the tone at ${session}`, await toneOf(page, "Session"), tone));
  }

  await shows(page, "Weekly", "40%");

  return faults;
}

function checksAfter(words: string) {
  return async (page: Page): Promise<string[]> => {
    await isSoon(page, "Weekly", "40%");
    await page.waitForTimeout(IDLE_MS);
    await isSoon(page, "Weekly", "40%");
    await say(page, words);
    await shows(page, "Weekly", "6%");

    return same("the tone", await toneOf(page, "Weekly"), "full");
  };
}

async function fillsUpAgain(page: Page): Promise<string[]> {
  await isSoon(page, "Session", "8%");
  await shows(page, "Session", "100%");

  return same("the tone", await toneOf(page, "Session"), "usual");
}

async function checksAtSignIn(page: Page): Promise<string[]> {
  const unavailable = row(page, "Limits");

  await unavailable.waitFor({ timeout: SOON_MS });

  const told = await unavailable.getAttribute("aria-label");

  await say(page, "reply");
  await shows(page, "Weekly", "40%");

  return [
    ...same("why it is unavailable", told, "Limits: Not signed in."),
    ...same("the row without numbers", await unavailable.count(), 0),
  ];
}

async function tellsWhyNot(page: Page): Promise<string[]> {
  const unavailable = row(page, "Limits");

  await unavailable.getByText("Unavailable").waitFor({ timeout: SOON_MS });
  await unavailable.click();
  await view(page).getByText("Could not read limits.").waitFor();
  await page.keyboard.press("Escape");
  await view(page).waitFor({ state: "detached" });

  return [];
}

async function opensTheView(page: Page): Promise<string[]> {
  await row(page, "Weekly").first().hover();
  await page.getByText(/^Weekly: 40% left\s+Resets tomorrow at .+\s+Under pace$/).waitFor();
  await row(page, "Session").click();
  await view(page).waitFor();
  await page.keyboard.press("Escape");
  await view(page).waitFor({ state: "detached" });
  await untilFocused(page, "Message");
  await tabTo(page, WEEK);
  await page.keyboard.press("Enter");
  await view(page).waitFor();
  await page.keyboard.press("Escape");
  await view(page).waitFor({ state: "detached" });
  await untilFocused(page, WEEK);

  return [];
}

async function closesTheCardFirst(page: Page): Promise<string[]> {
  await page.keyboard.press(CARD_KEY);
  await overOf(page).waitFor();

  const weekly = groupOf(overOf(page)).getByRole("button", { name: WEEK });

  await weekly.click();
  await view(page).waitFor();

  const faults = await is("the card", () => overOf(page).count(), 0);

  await settle(page);
  await page.waitForFunction(() => document.activeElement?.closest("[data-usage]") !== null);
  await page.keyboard.press("Escape");
  await view(page).waitFor({ state: "detached" });

  return [...faults, ...(await is("the card after it", () => overOf(page).count(), 0))];
}

async function followsModelAndAgent(page: Page): Promise<string[]> {
  const ofModel = row(page, "Weekly · Large");

  await isSoon(page, "Weekly", "40%");
  await thought(page);
  await shows(page, "Weekly · Large", "91%");
  await pickModel(page, "Fake Small");

  const faults = await is("the row of another model", () => ofModel.count(), 0);

  await shows(page, "Weekly", "40%");
  await pickModel(page, "Fake Large");
  await shows(page, "Weekly · Large", "91%");

  const picker = await openOptions(page);

  await showAgent(picker, "Second fake agent");
  await picker.getByRole("option", { name: "Second Wide" }).click();
  await page.keyboard.press("Escape");

  return [
    ...faults,
    ...(await is("the limits of an agent without any", () => groupOf(cardOf(page)).count(), 0)),
  ];
}

const OFTEN = { HARNESS_LIMITS_SECONDS: "1" };

const CASES: Case[] = [
  { name: "live", start: { ...fake("usual"), speed: "real" }, play: followsTheTurn },
  { name: "the end of a turn", start: fake("usual,low", OFTEN), play: checksAfter("reply") },
  { name: "a failed turn", start: fake("usual,low", OFTEN), play: checksAfter("error") },
  { name: "a reset", start: fake("resets", OFTEN), play: fillsUpAgain },
  {
    name: "a sign-in",
    start: fake("signIn,usual", { HARNESS_FAKE_OPEN_MS: "500" }),
    play: checksAtSignIn,
  },
  { name: "a failure", start: fake("fail"), play: tellsWhyNot },
  { name: "the rows", start: fake("usual"), play: opensTheView },
  { name: "narrow", start: fake("usual"), look: SMALLEST, play: closesTheCardFirst },
  {
    name: "model and agent",
    start: fake("usual", { HARNESS_FAKE_SECOND: "ready" }),
    play: followsModelAndAgent,
  },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(
    browser,
    CASES.map((one) => ({ look: WIDE, ...one })),
  );
}
