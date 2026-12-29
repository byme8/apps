import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { messageOf, NEW, same, threadRow } from "../support/threads";
import { isGone, opens, view } from "../support/usage/view";
import {
  asOnWindows,
  barTells,
  dragStays,
  fromAPage,
  keyOpensAndCloses,
  onAMac,
  onWindows,
} from "../support/usage/ways";

const CARDS = ["Session", "62%", "Weekly", "40%", "Weekly · Large", "91%"];
const FAILED = "Fake agent: Could not read limits. Shown as of";

const NOTHING = {
  none: "No agent reports subscription limits.",
  empty: "Fake agent: No limits reported.",
  signIn: "Fake agent: Not signed in.",
  never: "Checking limits…",
};

async function showsAndKeeps(page: Page): Promise<string[]> {
  await opens(page);
  await view(page).getByText("62%").waitFor();

  const lines = (await view(page).innerText()).split("\n");
  const shown = CARDS.filter((word) => lines.includes(word));

  await view(page).getByRole("button", { name: "Refresh limits" }).click();
  await view(page).getByText(FAILED).waitFor();
  await view(page).getByText("62%").waitFor();

  return same("the cards", shown, CARDS);
}

async function holdsKeys(page: Page): Promise<string[]> {
  const rows = () => page.locator("aside").first().innerText();

  await threadRow(page, NEW).waitFor();

  const before = await rows();

  await opens(page);
  await page.keyboard.press("ControlOrMeta+n");
  await page.keyboard.press("Control+Tab");
  await page.keyboard.type("abc");
  await page.keyboard.press("ControlOrMeta+a");
  await settle(page);

  const selected = await page.evaluate(() => getSelection()?.toString());

  await page.keyboard.press("Escape");
  await isGone(page);

  return [
    ...same("the threads", await rows(), before),
    ...same("the message box", await messageOf(page).inputValue(), ""),
    ...same("the selection", selected, ""),
  ];
}

async function closesByPress(page: Page): Promise<string[]> {
  await opens(page);
  await view(page).getByRole("button", { name: "Close" }).click();
  await isGone(page);
  await opens(page);
  await page.getByTestId("usage-behind").click({ position: { x: 4, y: 4 } });

  return isGone(page);
}

async function staysBelowAQuestion(page: Page): Promise<string[]> {
  await say(page, "long");
  await opens(page);
  await page.keyboard.press("ControlOrMeta+q");

  const question = page.getByRole("alertdialog");

  await untilFocused(page, "Cancel");
  await page.keyboard.press("Escape");
  await question.waitFor({ state: "detached" });

  const isOpen = await view(page).isVisible();

  await settle(page);
  await page.keyboard.press("Escape");
  await view(page).waitFor({ state: "detached" });

  return same("the view after the question", isOpen, true);
}

const LINES: Case[] = Object.entries(NOTHING).map(([way, line]) => ({
  name: way,
  start: { env: { HARNESS_FAKE_LIMITS: way } },
  play: async (page) => {
    await opens(page);
    await view(page).getByText(line).waitFor();

    return [];
  },
}));

const CASES: Case[] = [
  {
    name: "cards",
    start: { env: { HARNESS_FAKE_LIMITS: "usual,fail" } },
    play: showsAndKeeps,
  },
  { name: "keys", play: holdsKeys },
  { name: "closing", play: closesByPress },
  { name: "the key", play: keyOpensAndCloses },
  { name: "a drag", play: dragStays },
  { name: "the bar", play: barTells },
  { name: "from a page", play: fromAPage },
  { name: "the terminal", play: onAMac },
  { name: "the terminal on Windows", look: { before: asOnWindows }, play: onWindows },
  { name: "a question above", start: { speed: "slow" }, play: staysBelowAQuestion },
  ...LINES,
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
