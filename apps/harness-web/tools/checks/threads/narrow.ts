import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { allow, focusedIn, panelOf, settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { newThread, same, threadRow } from "../support/threads";

const SMALLEST = { width: 480, height: 360 };
const NARROW = { width: 639, height: 700 };
const TITLE = "Measure the rows again after the change of the font";
const OPEN_KEY = "ControlOrMeta+b";

function sidebar(page: Page) {
  return page.getByRole("complementary", { name: "Threads" });
}

function button(page: Page) {
  return page.locator("header").getByRole("button", { name: "Threads" });
}

async function two(page: Page): Promise<void> {
  await say(page, "Other\nunknown");
  await untilIdle(page, "I am a fake agent");
  await button(page).click();
  await sidebar(page).getByRole("button", { name: "New thread", exact: true }).click();
  await sidebar(page).waitFor({ state: "hidden" });
  await page.getByRole("heading", { name: /^What should we build/ }).waitFor();
  await say(page, `${TITLE}\nunknown`);
  await untilIdle(page, "I am a fake agent");
}

async function comesAndGoes(page: Page): Promise<string[]> {
  const faults = same("the sidebar at first", await sidebar(page).count(), 0);

  await two(page);

  const ways: [string, () => Promise<void>][] = [
    ["Escape", () => page.keyboard.press("Escape")],
    [OPEN_KEY, () => page.keyboard.press(OPEN_KEY)],
    ["a click beside it", () => page.mouse.click((page.viewportSize()?.width ?? 0) - 10, 200)],
    ["Enter", () => page.keyboard.press("Enter")],
    ["a click on a thread", () => threadRow(page, "Other").click()],
  ];

  for (const [way, close] of ways) {
    await page.keyboard.press(OPEN_KEY);
    await sidebar(page).waitFor();
    await settle(page);

    const inside = await focusedIn(page);

    await close();
    await sidebar(page).waitFor({ state: "hidden" });
    await untilFocused(page, "Message");
    faults.push(...same(`the focus before ${way}`, inside.includes(", Fake agent"), true));
  }

  await page.setViewportSize({ width: 641, height: 700 });
  await sidebar(page).waitFor();

  return [...faults, ...same("the button", await button(page).count(), 0)];
}

async function isWhole(page: Page, role: "alertdialog" | "menu"): Promise<string[]> {
  const popup = page.getByRole(role);

  await popup.waitFor();
  await settle(page);

  const cut = await popup.evaluate((box) => {
    return [box, ...box.querySelectorAll("button, input, [role=menuitem]")]
      .map((part) => part.getBoundingClientRect())
      .filter(({ left, top, right, bottom }) => {
        return left < 0 || top < 0 || right > innerWidth || bottom > innerHeight;
      }).length;
  });

  return same(`parts of the ${role} outside the window`, cut, 0);
}

async function fits(page: Page): Promise<string[]> {
  await two(page);

  const title = page.getByRole("button", { name: `Actions for “${TITLE}”` });

  await title.click();

  const faults = await isWhole(page, "menu");

  await page.getByRole("menuitem", { name: "Rename…" }).click();
  faults.push(...(await isWhole(page, "alertdialog")));
  await page.keyboard.press("Escape");
  await say(page, "steps slow");
  await page.keyboard.press("ControlOrMeta+q");
  faults.push(...(await isWhole(page, "alertdialog")));
  await page.keyboard.press("Escape");

  const isSideways = await page.evaluate(() => document.documentElement.scrollWidth > innerWidth);

  return [...faults, ...same("the window scrolls sideways", isSideways, false)];
}

async function answers(page: Page): Promise<string[]> {
  await say(page, "edit");
  await panelOf(page).waitFor();
  await allow(page);
  await page.getByText("Done. The list no longer jumps").waitFor();

  return [];
}

async function wideAndBack(page: Page): Promise<string[]> {
  await page.setViewportSize({ width: 1000, height: 700 });
  await newThread(page);
  await threadRow(page, "New thread").focus();
  await page.setViewportSize(NARROW);
  await sidebar(page).waitFor({ state: "hidden" });
  await untilFocused(page, "Message");

  return [];
}

const CASES: Case[] = [
  { name: "480 x 360, over the conversation", look: SMALLEST, play: comesAndGoes },
  { name: "639 wide, over the conversation", look: NARROW, play: comesAndGoes },
  { name: "480 x 360, menus and dialogs", look: SMALLEST, play: fits },
  { name: "480 x 360, a permission", look: SMALLEST, play: answers },
  { name: "the window becomes narrow", play: wideAndBack },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
