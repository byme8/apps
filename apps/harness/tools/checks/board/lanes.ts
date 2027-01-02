import type { Locator, Page } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { focusedIn, settle, tabTo, untilFocused } from "../support/acting";
import { finishAll, openerOf } from "../support/board/acting";
import type { Case } from "../support/cases";
import { buildTree } from "../support/together/real";
import { messageOf, newThread, same, threadRow } from "../support/threads";

const FAILS = "Slow start";
const PHONE = { width: 400, height: 800 };
const PARTS = { needsYou: /(\d+) needs? you/, ready: /(\d+) ready/, working: /(\d+) working/ };

async function grouped(page: Page): Promise<void> {
  await buildTree(page);
  await newThread(page);
  await say(page, `${FAILS}\nerror`);
  await threadRow(page, `${FAILS}, Fake agent, Failed`).waitFor();
  await newThread(page);
  await page.getByRole("button", { name: "Apparatus", exact: true }).click();
  await openerOf(page, FAILS).waitFor();
  await tabTo(page, "None");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.locator("[data-lane]").first().waitFor();
  await settle(page);
}

function lanes(page: Page): Promise<string> {
  return page
    .locator("[data-lane]")
    .evaluateAll((all) => all.map((one) => one.getAttribute("aria-label")).join(" | "));
}

function counted(text: string, part: RegExp): number {
  return Number(part.exec(text)?.[1] ?? 0);
}

async function counts(page: Page): Promise<string[]> {
  const rows = await page
    .locator("[data-lane-row]")
    .evaluateAll((all) => all.map((one) => one.getAttribute("aria-label") ?? ""));

  const heads = new Map<string, number>();

  for (const column of Object.keys(PARTS)) {
    const words = await page.locator(`[data-names=${column}]`).innerText();

    heads.set(column, Number(/\d+/.exec(words)?.[0]));
  }

  await openerOf(page, FAILS).click();

  const strip = await page.getByTestId("board-strip").innerText();

  return Object.entries(PARTS).flatMap(([column, part]) => {
    const sum = rows.reduce((total, row) => total + counted(row, part), 0);

    return [
      ...same(`the boards in ${column}`, sum, heads.get(column)),
      ...same(`the strip in ${column}`, counted(strip, part), heads.get(column)),
    ];
  });
}

async function byKeys(page: Page): Promise<string[]> {
  await grouped(page);

  const faults = same("the boards", await lanes(page), "Release | No group");
  const first = page.locator("[data-lane-row]").first();

  await first.focus();
  await page.keyboard.press("ArrowLeft");
  await settle(page);
  faults.push(...same("folded", await first.getAttribute("aria-expanded"), "false"));
  await page.keyboard.press("ArrowDown");
  await untilFocused(page, /^No group/);
  await page.keyboard.press("ArrowDown");
  await untilFocused(page, new RegExp(FAILS));
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Alt+ArrowUp");
  await settle(page);
  faults.push(...same("moved up", await lanes(page), "No group | Release"));
  await untilFocused(page, /^No group/);
  await page.keyboard.press("End");
  await untilFocused(page, /^Release/);
  await page.keyboard.press("ArrowRight");
  await settle(page);

  return [...faults, ...(await counts(page))];
}

async function inStack(page: Page): Promise<string[]> {
  await finishAll(page, { Ends: "sort-ready", Waits: "sort-unclear" });
  await page.setViewportSize(PHONE);
  await page.locator("[data-flow=stack]").waitFor();
  await openerOf(page, "Waits").focus();
  await page.keyboard.press("ArrowRight");
  await untilFocused(page, /Ends/);
  await page.keyboard.press("ArrowLeft");
  await untilFocused(page, /Waits/);

  return [];
}

async function twice(page: Page): Promise<void> {
  await page.keyboard.press("Shift");
  await page.keyboard.press("Shift");
}

async function picked(page: Page, box: Locator): Promise<string[]> {
  await tabTo(page, /^Options|^Model|^Agent/);
  await page.keyboard.press("Enter");
  await settle(page);
  await page.keyboard.press("Escape");
  await settle(page);

  return same("the box after Escape in its picker", await box.count(), 1);
}

async function newTask(page: Page): Promise<string[]> {
  await finishAll(page, { Ends: "sort-ready" });

  const box = page.getByRole("dialog", { name: "New task" });
  const opener = openerOf(page, "Ends");

  await opener.focus();

  const card = await focusedIn(page);

  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await settle(page);

  const faults = same("the box after Shift+Tab", await box.count(), 0);

  await opener.focus();
  await twice(page);
  await untilFocused(page, "New task");
  await page.keyboard.type("Icons ARE blurry");
  faults.push(...(await picked(page, box)));
  await page.keyboard.press("Escape");
  await box.waitFor({ state: "detached" });
  await untilFocused(page, card);

  await page.keyboard.press("Enter");
  await messageOf(page).waitFor();
  await twice(page);
  await untilFocused(page, "New task");

  const kept = await box.getByRole("textbox").inputValue();

  await page.keyboard.press("Enter");
  await box.waitFor({ state: "detached" });
  await page.keyboard.press("Escape");
  await page.getByTestId("bottom-row").waitFor();

  return [...faults, ...same("the kept text", kept, "Icons ARE blurry")];
}

export const inLanes: Case[] = [
  { name: "boards by keys, and their counts", play: byKeys },
  { name: "the narrow sections by keys", play: inStack },
  { name: "the New task box by keys", play: newTask },
];
