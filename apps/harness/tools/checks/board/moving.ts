import type { Page } from "../../../web/node_modules/@playwright/test";
import { focusedIn, settle, tabTo, untilFocused } from "../support/acting";
import { dragTo, finishAll, inColumn, openerOf } from "../support/board/acting";
import type { Case } from "../support/cases";

const TITLE = "Slow start";

const PLACES = [
  { column: "parked", name: "Parked", words: "You parked it" },
  { column: "needsYou", name: "Needs you", words: "Decide" },
  { column: "done", name: "Done", words: TITLE },
  { column: "ready", name: "Ready", words: TITLE },
];

async function isIn(page: Page, { column, words }: (typeof PLACES)[number]): Promise<void> {
  await inColumn(page, column, TITLE).getByText(words).first().waitFor();
}

async function byDragging(page: Page): Promise<string[]> {
  await finishAll(page, { [TITLE]: "sort-ready" });
  await inColumn(page, "ready", TITLE).waitFor();

  for (const place of PLACES) {
    await dragTo(page, TITLE, place.column);
    await isIn(page, place);
  }

  return [];
}

async function byKeys(page: Page): Promise<string[]> {
  await finishAll(page, { [TITLE]: "sort-ready" });
  await inColumn(page, "ready", TITLE).waitFor();

  for (const place of PLACES) {
    await openerOf(page, TITLE).focus();
    await tabTo(page, `Move ${TITLE} to`);
    await page.keyboard.press("Enter");
    await page.getByRole("menu").waitFor();
    await settle(page);

    for (let pressed = 0; pressed < PLACES.length; pressed += 1) {
      if ((await focusedIn(page)) === place.name) {
        break;
      }

      await page.keyboard.press("ArrowDown");
      await settle(page);
    }

    await untilFocused(page, place.name);
    await page.keyboard.press("Enter");
    await page.getByRole("menu").waitFor({ state: "detached" });
    await isIn(page, place);
  }

  return [];
}

async function sorted(page: Page): Promise<string[]> {
  await finishAll(page, {
    "Slow start": "sort-ready",
    "Baked lighting": "sort-decide",
    "Paint on props": "sort-parked",
    "Zoom for images": "sort-check",
  });

  await inColumn(page, "ready", "Slow start").waitFor();
  await inColumn(page, "needsYou", "Baked lighting").getByText("Decide").waitFor();
  await inColumn(page, "parked", "Paint on props").waitFor();
  await inColumn(page, "needsYou", "Zoom for images").getByText("Check").waitFor();
  await page.getByRole("button", { name: "Done: Zoom for images", exact: true }).click();
  await inColumn(page, "done", "Zoom for images").waitFor();

  return [];
}

export const moving: Case[] = [
  { name: "sorted", play: sorted },
  { name: "moved by dragging", play: byDragging },
  { name: "moved by keys", play: byKeys },
];
