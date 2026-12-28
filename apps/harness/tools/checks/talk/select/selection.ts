import type { Browser, Locator, Page } from "../../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../app";
import {
  clipboardOf,
  copied,
  emptyClipboard,
  lacking,
  replyOf,
  rowOf,
  settle,
} from "../../support/acting";
import { type Case, playAll } from "../../support/cases";

const FIRST = "I look at the list first.";
const LAST = "Done. The list no longer jumps after a resize.";
const EDIT = "Edit src/list/scroll.rs";
const FAR = 3_000;
const STEP = 300;

const WHOLE = [
  "look at the list first.",
  "Read src/list/scroll.rs",
  "keeps the old heights.",
  EDIT,
  "return;",
  "self.heights = self.rows.iter().map(|row| row.measure(width)).collect();",
  "Done. The list",
];

async function placeOf(words: Locator, share: number): Promise<{ x: number; y: number }> {
  const { x, y, width, height } = await words.evaluate((element) => {
    const range = document.createRange();

    range.selectNodeContents(element);

    const box = range.getBoundingClientRect();

    return { x: box.x, y: box.y, width: box.width, height: box.height };
  });

  return { x: x + width * share, y: y + height / 2 };
}

async function drag(page: Page, from: Locator, to: Locator): Promise<void> {
  const start = await placeOf(from, 0.01);
  const end = await placeOf(to, 0.9);

  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move((start.x + end.x) / 2, (start.y + end.y) / 2, { steps: 8 });
  await page.mouse.move(end.x, end.y, { steps: 8 });
  await page.mouse.up();
}

async function scrollBy(page: Page, way: number): Promise<void> {
  await page.mouse.move(650, 200);

  for (let gone = 0; gone < Math.abs(way); gone += STEP) {
    await page.mouse.wheel(0, Math.sign(way) * STEP);
    await page.waitForTimeout(30);
  }

  await settle(page);
}

async function acrossEntries(page: Page): Promise<string[]> {
  await say(page, "long");
  await untilIdle(page, "Reply 200");
  await say(page, "edit yes");
  await untilIdle(page, LAST);
  await rowOf(page, EDIT).click();
  await page.locator("[data-entry]").getByText("return;").waitFor();
  await settle(page);
  await drag(page, replyOf(page, FIRST), replyOf(page, LAST));
  await scrollBy(page, -FAR);

  const byKey = await copied(page);

  await scrollBy(page, FAR + STEP);
  await emptyClipboard(page);
  await replyOf(page, LAST).click({ button: "right", position: { x: 20, y: 8 } });
  await page.getByRole("menuitem", { name: "Copy", exact: true }).click();
  await settle(page);

  const byMenu = await clipboardOf(page);

  return [
    ...lacking(byKey, WHOLE),
    ...lacking(byMenu, WHOLE).map((fault) => `by the menu: ${fault}`),
  ];
}

async function pressesNothing(page: Page): Promise<string[]> {
  await say(page, "edit yes");
  await untilIdle(page, LAST);

  const row = rowOf(page, "Read src/list/scroll.rs");

  await drag(page, replyOf(page, FIRST), row);
  await settle(page);

  const isOpen = (await row.getAttribute("aria-expanded")) === "true";
  const text = await copied(page);

  return [
    ...(isOpen ? ["the end of a drag opened the row"] : []),
    ...lacking(text, ["at the list"]),
  ];
}

async function byButton(page: Page): Promise<string[]> {
  await say(page, "reply");
  await untilIdle(page, "cargo run --example list");
  await emptyClipboard(page);
  await page.getByRole("button", { name: "Copy the code" }).last().click();
  await page.getByRole("button", { name: "Copied" }).waitFor();

  const code = await clipboardOf(page);

  await page.getByRole("button", { name: "Copy the response" }).click();
  await settle(page);

  const reply = await clipboardOf(page);
  const isCode = code.trimEnd() === "cargo run --example list -- --rows 10000";

  return [
    ...(isCode ? [] : [`Copy the code gives ${JSON.stringify(code)}`]),
    ...lacking(reply, [
      "```rust",
      "| Rows | Before |",
      "- [x] Forget the heights",
      "```\ncargo run",
    ]),
  ];
}

const CASES: Case[] = [
  { name: "from a reply over rows and a diff", play: acrossEntries },
  { name: "a drag that ends on a row", play: pressesNothing },
  { name: "the copy buttons", play: byButton },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 1);
}
