import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle, untilFocused } from "../support/acting";
import { cite, is, overOf, runOf, SMALLEST, stackOf, subAgent, thought } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { messageOf } from "../support/threads";

const CARD_KEY = "Meta+Shift+b";
const THREADS_KEY = "ControlOrMeta+b";
const EXPORTER = "Find the exporter";

function threads(page: Page): Locator {
  return page.getByRole("complementary", { name: "Threads" });
}

function shown(part: Locator): () => Promise<boolean> {
  return () => part.isVisible();
}

async function overEachOther(page: Page): Promise<string[]> {
  await thought(page);
  await page.keyboard.press(CARD_KEY);
  await overOf(page).waitFor();
  await page.keyboard.press(THREADS_KEY);
  await threads(page).waitFor();

  const faults = await is("the card under the threads", shown(overOf(page)), false);

  await page.keyboard.press(CARD_KEY);
  await overOf(page).waitFor();
  faults.push(...(await is("the threads under the card", shown(threads(page)), false)));
  await page.keyboard.press("Escape");
  await untilFocused(page, "Message");
  await page.locator("header").getByRole("button", { name: "Threads" }).click();
  await threads(page).waitFor();

  faults.push(
    ...(await is(
      "the gear",
      shown(threads(page).getByRole("button", { name: /^Settings/ })),
      true,
    )),
  );

  await page.keyboard.press("Escape");

  return [...faults, ...(await is("both are gone", shown(threads(page)), false))];
}

async function titleMenu(page: Page): Promise<string[]> {
  await thought(page);
  await page.keyboard.press(CARD_KEY);
  await overOf(page).waitFor();
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Actions for “Think”" }).click();
  await page.getByRole("menuitem", { name: "Rename…" }).click();
  await untilFocused(page, "Name");
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("Renamed");
  await page.keyboard.press("Enter");

  return is("the new name", () => page.getByRole("heading", { level: 1 }).innerText(), "Renamed");
}

async function fits(part: Locator): Promise<boolean> {
  return part.evaluate((element) => {
    const { left, top, right, bottom } = element.getBoundingClientRect();

    return left >= 0 && top >= 0 && right <= innerWidth && bottom <= innerHeight;
  });
}

async function subAgents(page: Page): Promise<string[]> {
  await say(page, "sub-agents-states");
  await page.getByText("Two sub-agents work until you press Stop.").waitFor();
  await page.keyboard.press(CARD_KEY);
  await overOf(page).waitFor();

  const faults = await is("the card is whole", () => fits(overOf(page)), true);

  await subAgent(page, EXPORTER).click();
  await runOf(page).getByRole("heading", { name: EXPORTER }).waitFor();
  faults.push(...(await is("the card makes room", shown(overOf(page)), false)));
  faults.push(...(await is("the view is whole", () => fits(runOf(page)), true)));
  await page.keyboard.press("Escape");
  await runOf(page).waitFor({ state: "detached" });
  await untilFocused(page, "Message");
  await page.getByRole("button", { name: "Stop", exact: true }).click();

  return faults;
}

async function citations(page: Page): Promise<string[]> {
  await thought(page);

  for (const words of ["I clear both in the same place", "The list and the cache"]) {
    await cite(page, words, "Why?");
  }

  await settle(page);

  const send = page.getByRole("button", { name: "Send", exact: true });

  const faults = [
    ...(await is("Send is in the window", () => fits(send), true)),
    ...(await is("the message is in the window", () => fits(messageOf(page)), true)),
  ];

  await send.click();
  await stackOf(page).waitFor({ state: "detached" });
  await untilIdle(page, "I am a fake agent");

  return faults;
}

const CASES: Case[] = [
  { name: "the card and the threads", look: SMALLEST, play: overEachOther },
  { name: "the menu of the title", look: SMALLEST, play: titleMenu },
  { name: "sub-agents", look: SMALLEST, play: subAgents },
  { name: "citations", look: SMALLEST, play: citations },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
