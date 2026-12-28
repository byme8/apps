import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { focusedIn, settle, tabTo, untilFocused } from "../support/acting";
import { cite, is, runOf, SECOND, subAgent, thought, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { messageOf } from "../support/threads";
import { walked } from "../talk/reach";

const EXPORTER = /^Find the exporter, working, 2 hours \d+ minutes/;
const VIEW_KEYS = ["End", "Home", "PageDown", "PageUp", "ArrowDown", "ArrowUp"];

async function reaches(page: Page, wanted: (string | RegExp)[]): Promise<string[]> {
  await settle(page);

  const { names, faults } = await walked(page);

  const missed = wanted.filter((one) => {
    return !names.some((name) => (typeof one === "string" ? name === one : one.test(name)));
  });

  return [...missed.map((one) => `Tab does not reach ${String(one)}`), ...faults];
}

async function card(page: Page): Promise<string[]> {
  await say(page, "sub-agents-states");
  await page.getByText("Two sub-agents work until you press Stop.").waitFor();

  return reaches(page, [
    "Message",
    "Stop",
    "Thread details",
    /^Open the folder/,
    EXPORTER,
    /^Compare the totals/,
  ]);
}

function topOf(page: Page): Promise<number> {
  return runOf(page)
    .locator('[data-testid="conversation"] > *')
    .evaluate((view) => Math.round(view.scrollTop));
}

async function byKeys(page: Page): Promise<string[]> {
  await say(page, "sub-agents-states");
  await page.getByText("Two sub-agents work until you press Stop.").waitFor();
  await tabTo(page, EXPORTER);
  await page.keyboard.press("Enter");
  await runOf(page).waitFor();
  await settle(page);

  const tops: number[] = [];

  for (const key of VIEW_KEYS) {
    await page.keyboard.press(key);
    await settle(page);
    tops.push(await topOf(page));
  }

  const [end = 0, home = 0, down = 0, up = 0, lineDown = 0, lineUp = 0] = tops;

  const ways = [end > 0, home === 0, down > 0, up < down, lineDown > up, lineUp < lineDown];

  const faults = await is(
    `${VIEW_KEYS} (${tops})`,
    () => ways,
    ways.map(() => true),
  );

  faults.push(...(await reaches(page, ["Back to the thread", EXPORTER])));
  await tabTo(page, "Back to the thread");
  await page.keyboard.press("Enter");
  await runOf(page).waitFor({ state: "detached" });

  return [...faults, ...(await is("the focus after it", () => focusedIn(page), "Message"))];
}

async function citations(page: Page): Promise<string[]> {
  await thought(page);
  await cite(page, "I clear both in the same place", "Why?");
  await messageOf(page).fill("a word");

  return reaches(page, ["Comment on Reply", "Remove citation 1", "Message", "Send"]);
}

async function backFromClick(page: Page): Promise<string[]> {
  await say(page, "sub-agents-silent");
  await page.getByText("The sub-agent has ended and said nothing.").waitFor();
  await messageOf(page).fill("a word");
  await subAgent(page, "Look at the columns").click();

  const words = "Fake agent did not report what this one did.";
  const faults = await is("the foot", () => runOf(page).getByText(words).count(), 1);

  await page.keyboard.press("Escape");
  await untilFocused(page, "Message");

  return faults;
}

const CASES: Case[] = [
  { name: "Tab through the card", look: WIDE, play: card },
  { name: "a sub-agent by keys", look: { width: 1280, height: 420 }, play: byKeys },
  { name: "Tab through the citations", start: SECOND, look: WIDE, play: citations },
  { name: "a silent sub-agent", look: WIDE, play: backFromClick },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
