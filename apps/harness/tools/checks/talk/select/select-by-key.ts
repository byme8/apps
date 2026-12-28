import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../app";
import { copied, emptyClipboard, replyOf, rowOf } from "../../support/acting";
import { type Case, playAll } from "../../support/cases";
import { same } from "../../support/threads";

const OWN = "edit yes";
const FIRST = "I look at the list first.";
const LAST = "Done. The list no longer jumps after a resize.";
const READ = "Read src/list/scroll.rs";
const WRITTEN = "a message\nnot sent";
const WORD = "look";
const ALL = "ControlOrMeta+a";
const PLACE = { position: { x: 20, y: 8 } };

async function started(page: Page): Promise<void> {
  await say(page, OWN);
  await untilIdle(page, LAST);
}

async function all(page: Page): Promise<string> {
  await emptyClipboard(page);
  await page.keyboard.press(ALL);

  return (await copied(page)).trim();
}

async function ofPressed(page: Page): Promise<string[]> {
  await started(page);
  await replyOf(page, FIRST).click(PLACE);

  const reply = await all(page);

  await page.locator("[data-entry]").getByText(OWN).click();

  const own = await all(page);

  await replyOf(page, FIRST).dblclick(PLACE);
  await page.keyboard.press("Shift+ArrowRight");
  await page.keyboard.press("Shift+ArrowRight");

  return [
    ...same("the pressed reply", reply, FIRST),
    ...same("the own message", own, OWN),
    ...same("a word and two letters more", await copied(page), `${WORD} a`),
  ];
}

async function ofRow(page: Page): Promise<string[]> {
  await started(page);
  await page.getByLabel("Message", { exact: true }).fill(WRITTEN);
  await rowOf(page, READ).click();

  const title = await all(page);
  const output = page.locator("[data-entry]").getByRole("region", { name: "Output" }).first();
  const text = (await output.innerText()).trim();

  await output.click(PLACE);

  return [
    ...same("a press on a row leaves it to the field", title, WRITTEN),
    ...same("the output of an opened row", await all(page), text),
  ];
}

async function ofNothing(page: Page): Promise<string[]> {
  await started(page);

  const field = page.getByLabel("Message", { exact: true });

  await field.fill(WRITTEN);
  await replyOf(page, FIRST).click(PLACE);

  const { x = 0, y = 0 } = (await page.getByTestId("conversation").boundingBox()) ?? {};

  await page.mouse.click(x + 8, y + 8);

  const text = await all(page);

  await page.keyboard.press("Backspace");

  return [...same("the field", text, WRITTEN), ...same("emptied", await field.inputValue(), "")];
}

const CASES: Case[] = [
  { name: "Cmd+A for the pressed text", play: ofPressed },
  { name: "Cmd+A at a tool row", play: ofRow },
  { name: "Cmd+A with nothing pressed", play: ofNothing },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 1);
}
