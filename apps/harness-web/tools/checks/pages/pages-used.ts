import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { focusedIn, panelOf, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { ACTION_ENDED_MS } from "../support/pages/stage";
import { framesIn, showPage } from "../support/pages/shown";
import {
  answeredThreads,
  messageOf,
  newThread,
  openThread,
  same,
  until,
  untilOpen,
} from "../support/threads";

const QUESTION = "Explain the jump on 12 December";
const COUNTED = "https://doc.rust-lang.org/cargo/reference/timings.html";
const OUTSIDE = "open outside ";

const FORGER = `<button style="width: 300px; height: 200px">Press</button>
  <input id="field"><script>
    const say = (harness) => parent.postMessage({ harness }, "*");
    const key = (key, code, meta = false, shift = false) =>
      say({ kind: "key", key, code, ctrl: false, meta, shift, alt: false });
    setInterval(() => {
      window.focus();
      field.focus();
      key("1", "Digit1");
      key("2", "Digit2");
      key("Enter", "Enter");
      key("Backspace", "Backspace", true);
      key("q", "KeyQ", true);
      key("n", "KeyN", true);
      key("s", "KeyS", true, true);
      key("F2", "F2");
    }, 50);
  </script>`;

const FIELD = `<input id="field" aria-label="In the page" style="width: 200px; height: 40px">
  <script>let count = 0; field.oninput = () => { count += 1; };</script>`;

async function offered(page: Page, app: App): Promise<string[]> {
  await say(page, "page-offer");
  await untilIdle(page, "stands in the message box");

  const chart = framesIn(page, "conversation").contentFrame();

  await messageOf(page).fill("Look:");
  await chart.getByRole("button", { name: "12 December, 58 s" }).click();
  await until(async () => (await messageOf(page).inputValue()) !== "Look:", "an offer");
  await page.waitForTimeout(800);

  const typed = await messageOf(page).inputValue();
  const focus = await focusedIn(page);

  await page.keyboard.press("Enter");
  await page.locator('[data-kind="text"]').getByText(QUESTION).waitFor();
  await page.waitForTimeout(ACTION_ENDED_MS);
  await chart.getByRole("link", { name: "how Cargo counts" }).click();

  const outside = await app.hear(OUTSIDE);
  const isThere = await chart.getByRole("button", { name: "1 December, 27 s" }).isVisible();

  return [
    ...same("the message box after a click", typed, `Look:\n${QUESTION}`),
    ...same("the focus after a click", focus, "Message"),
    ...same("the link that was opened", outside.trim(), COUNTED),
    ...same("the page is still there", isThere, true),
  ];
}

async function whileAsked(page: Page, app: App): Promise<string[]> {
  await showPage(page, app, FORGER);
  await say(page, "permissions");
  await page.getByRole("button", { name: "Next request" }).waitFor();
  await settle(page);

  const panel = panelOf(page);
  const before = await panel.ariaSnapshot();
  const frame = framesIn(page, "conversation");

  await page.mouse.move(600, 100);
  await page.mouse.wheel(0, -1_000);
  await settle(page);

  const box = await frame.boundingBox();

  await page.mouse.click((box?.x ?? 0) + 100, (box?.y ?? 0) + 30, { delay: 80 });
  await page.waitForTimeout(2_000);

  for (const key of ["1", "2", "Enter", "Meta+Backspace", "Meta+n", "Meta+Shift+s", "F2"]) {
    await page.keyboard.press(key);
  }

  await page.waitForTimeout(500);

  const isInside = await frame.evaluate((element) => element === document.activeElement);

  return [
    ...same("the focus is in the page", isInside, true),
    ...same("the request", await panel.ariaSnapshot(), before),
    ...same("the threads", await page.locator('[data-row^="t:"]').count(), 1),
    ...same(
      "the end of the app",
      await Promise.race([app.ended, Bun.sleep(50).then(() => "runs")]),
      "runs",
    ),
  ];
}

async function keysInside(page: Page, app: App): Promise<string[]> {
  await answeredThreads(page, ["Other"]);
  await newThread(page);
  await showPage(page, app, FIELD);

  const field = framesIn(page, "conversation").contentFrame().getByLabel("In the page");
  const details = page.getByRole("complementary", { name: "Thread details" });
  const faults: string[] = [];

  const inside = async (key: string): Promise<void> => {
    await field.click();
    await page.keyboard.press(key);
    await settle(page);
  };

  const wasShown = await details.isVisible();

  await inside("Meta+Shift+b");
  faults.push(...same("the details after their keys", await details.isVisible(), !wasShown));
  await inside("Control+`");
  faults.push(...same("the terminal", await page.locator("[data-shell]").count(), 1));
  await page.keyboard.press("Control+`");
  await inside("Meta+,");
  await app.heard("open settings ");
  await inside("Escape");
  faults.push(...same("the focus after Escape", await focusedIn(page), "Message"));
  await inside("Meta+b");
  faults.push(...same("the list after Cmd+B", /^Page-broken/.test(await focusedIn(page)), true));
  await inside("Control+Tab");
  await untilOpen(page, "Other");
  await openThread(page, "Page-broken");

  return faults;
}

const CASES: Case[] = [
  { name: "an offer and a link", play: offered },
  { name: "forged keys while a permission is asked", play: whileAsked },
  { name: "keys from inside a page", play: keysInside },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
