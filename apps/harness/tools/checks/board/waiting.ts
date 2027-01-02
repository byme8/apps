import type { Page } from "../../../web/node_modules/@playwright/test";
import { focusedIn, lacking, settle, tabTo, untilFocused } from "../support/acting";
import { cardOf, finishAll, inColumn, openerOf } from "../support/board/acting";
import type { Case } from "../support/cases";
import { messageOf, same } from "../support/threads";

const BEFORE = "Exporter";
const TITLE = "Release notes";

function startNow(page: Page) {
  return page.getByRole("button", { name: `Start now: ${TITLE}`, exact: true });
}

async function give(page: Page): Promise<void> {
  await finishAll(page, { Ends: "sort-ready" });
  await page.getByRole("button", { name: "New task", exact: true }).click();
  await untilFocused(page, "New task");
  await page.keyboard.type("board-after");
  await page.keyboard.press("Enter");
  await inColumn(page, "parked", TITLE).waitFor();
  await inColumn(page, "needsYou", BEFORE).getByText("Check").waitFor();
}

async function afterDone(page: Page): Promise<string[]> {
  await give(page);
  await openerOf(page, TITLE).focus();

  const name = await focusedIn(page);
  const faults = lacking(name, ["Waiting", TITLE, `Starts after ${BEFORE}`]);
  const move = cardOf(page, TITLE).getByRole("button", { name: `Move ${TITLE} to` });

  faults.push(...same("Move to on a waiting card", await move.count(), 0));
  await page.getByRole("button", { name: `Done: ${BEFORE}`, exact: true }).click();
  await inColumn(page, "done", BEFORE).waitFor();
  await inColumn(page, "needsYou", TITLE).getByText("Decide").waitFor();

  return [...faults, ...same("Start now after the start", await startNow(page).count(), 0)];
}

async function byKeys(page: Page): Promise<string[]> {
  await give(page);
  await openerOf(page, TITLE).focus();
  await tabTo(page, `Start now: ${TITLE}`);
  await page.keyboard.press("Enter");
  await inColumn(page, "needsYou", TITLE).getByText("Decide").waitFor();

  return [];
}

async function inConversation(page: Page): Promise<string[]> {
  await give(page);
  await openerOf(page, TITLE).click();
  await messageOf(page).waitFor();
  await settle(page);

  const stop = page.getByRole("button", { name: "Stop", exact: true });
  const faults = same("Stop in a waiting task", await stop.count(), 0);

  await startNow(page).click();
  await startNow(page).waitFor({ state: "detached" });
  await page.keyboard.press("Escape");
  await inColumn(page, "needsYou", TITLE).getByText("Decide").waitFor();

  return faults;
}

export const waiting: Case[] = [
  { name: "a waiting task starts after Done", play: afterDone },
  { name: "Start now by keys", play: byKeys },
  { name: "Start now in the conversation", play: inConversation },
];
