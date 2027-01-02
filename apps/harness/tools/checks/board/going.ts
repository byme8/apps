import type { Locator, Page } from "../../../web/node_modules/@playwright/test";
import { settle } from "../support/acting";
import { is } from "../support/around";
import { cardOf, finishAll, inColumn, openerOf } from "../support/board/acting";
import type { Case } from "../support/cases";

const WORDS = "Yes, go ahead.";
const TITLE = "Ship the fix";

async function timesSaid(page: Page, title: string): Promise<number> {
  await openerOf(page, title).click();
  await page.getByText(WORDS, { exact: true }).first().waitFor();

  return page.getByText(WORDS, { exact: true }).count();
}

async function once(page: Page): Promise<string[]> {
  await finishAll(page, { "Slow start": "sort-ready" });
  await page.getByRole("button", { name: "Go: Slow start", exact: true }).dblclick();
  await settle(page);

  return is("Go sends once", async () => (await timesSaid(page, "Slow start")) === 1, true);
}

async function selecting(page: Page, text: Locator): Promise<string[]> {
  const at = await text.boundingBox();

  if (!at) {
    throw new Error("the question has no place");
  }

  await page.mouse.move(at.x + 2, at.y + 6);
  await page.mouse.down();
  await page.mouse.move(at.x + at.width - 4, at.y + at.height - 4, { steps: 8 });

  const isDragged = async () =>
    (await cardOf(page, TITLE).evaluate((card) => getComputedStyle(card).opacity)) !== "1";

  const isSelected = () => page.evaluate(() => String(getSelection()).length > 0);

  const faults = [
    ...(await is("selecting the question drags the card", isDragged, false)),
    ...(await is("the question can be selected", isSelected, true)),
  ];

  await page.mouse.up();

  return faults;
}

async function asksFirst(page: Page): Promise<string[]> {
  await finishAll(page, { [TITLE]: "sort-push" });

  const question = page.getByRole("group", { name: `Go on with ${TITLE}?` });
  const text = question.getByText(/Shall I push/);

  await page.getByRole("button", { name: `Go: ${TITLE}`, exact: true }).click();
  await text.waitFor();
  await settle(page);
  await inColumn(page, "ready", TITLE).waitFor();

  const faults = await selecting(page, text);

  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await question.waitFor({ state: "detached" });
  await inColumn(page, "ready", TITLE).waitFor();

  await page.getByRole("button", { name: `Go: ${TITLE}`, exact: true }).click();
  await question.getByRole("button", { name: `Send “${WORDS}”` }).click();
  await question.waitFor({ state: "detached" });

  return [
    ...faults,
    ...(await is("it is sent once", async () => (await timesSaid(page, TITLE)) === 1, true)),
  ];
}

export const going: Case[] = [
  { name: "Go", play: once },
  { name: "Go with a risk", play: asksFirst },
];
