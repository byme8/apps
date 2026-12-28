import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { ANSWER, copied, replyOf, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";

const SAID = "I clear both in the same place";
const PLACE = { clickCount: 2, position: { x: 30, y: 8 } };

async function lands(page: Page, name: string | RegExp, wanted: string): Promise<string[]> {
  await settle(page);

  const field = page.getByRole("textbox", { name });
  const text = await field.inputValue();
  const isFocused = await field.evaluate((element) => element === document.activeElement);

  return [
    ...(text === wanted ? [] : [`the field holds ${JSON.stringify(text)}, not "${wanted}"`]),
    ...(isFocused ? [] : ["the field has no focus"]),
  ];
}

async function intoMessage(page: Page): Promise<string[]> {
  await say(page, "think");
  await untilIdle(page, SAID);
  await replyOf(page, SAID).click(PLACE);
  await page.keyboard.type("so");

  return lands(page, "Message", "so");
}

async function intoAnswer(page: Page): Promise<string[]> {
  await say(page, "think");
  await untilIdle(page, SAID);
  await say(page, "question");
  await page.getByRole("textbox", { name: ANSWER }).click();
  await replyOf(page, SAID).click(PLACE);
  await page.keyboard.type("so");

  return lands(page, ANSWER, "so");
}

async function pasted(page: Page): Promise<string[]> {
  await say(page, "think");
  await untilIdle(page, SAID);
  await replyOf(page, SAID).click(PLACE);

  const word = (await copied(page)).trim();

  await page.keyboard.press("ControlOrMeta+v");

  const field = page.getByRole("textbox", { name: "Message" });

  await settle(page);

  const text = (await field.inputValue()).trim();

  return text !== "" && text === word ? [] : [`${JSON.stringify(word)} was pasted as "${text}"`];
}

const CASES: Case[] = [
  { name: "a letter goes to the message", play: intoMessage },
  { name: "a letter goes to the answer", play: intoAnswer },
  { name: "a paste goes to the message", play: pasted },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES, 1);
}
