import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { SMALLEST } from "../support/around";
import { messageOf, same, until } from "../support/threads";
import { type Case, playAll } from "../support/cases";

const SLOW = { env: { HARNESS_FAKE_OPEN_MS: "3000" } };
const LATER_MS = 4_000;

async function givenBack(page: Page): Promise<string[]> {
  await say(page, "signin");
  await page.locator("header").getByRole("button", { name: "Threads" }).click();
  await page.getByTestId("threads-over").waitFor();
  await page.waitForTimeout(LATER_MS);
  await page.keyboard.press("Escape");
  await page.getByTestId("threads-over").waitFor({ state: "detached" });

  const text = (): Promise<string> => messageOf(page).inputValue();

  await until(async () => (await text()) !== "", "the text is given back").catch(() => {});

  const before = await text();

  await page.reload();
  await messageOf(page).waitFor();
  await until(async () => (await text()) !== "", "the text is kept").catch(() => {});

  return [
    ...same("the text under the threads", before, "signin"),
    ...same("the text after a reload", await text(), "signin"),
  ];
}

const CASES: Case[] = [
  { name: "given back under the threads", start: SLOW, look: SMALLEST, play: givenBack },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
