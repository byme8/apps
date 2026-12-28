import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { focusedIn, settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import {
  answeredThreads,
  messageOf,
  rowNames,
  same,
  threadRow,
  untilOpen,
} from "../support/threads";

const GROUP = "harness-demo, 3";
const COMMAND_B = "ControlOrMeta+b";

function named(title: string): string {
  return `${title}, Fake agent`;
}

async function presses(page: Page, steps: [key: string, focus: string][]): Promise<string[]> {
  const faults: string[] = [];

  for (const [key, focus] of steps) {
    await page.keyboard.press(key);
    await settle(page);
    faults.push(...same(`the focus after ${key}`, await focusedIn(page), focus));
  }

  return faults;
}

const THROUGH: [key: string, focus: string][] = [
  [COMMAND_B, named("C")],
  ["ArrowDown", named("B")],
  ["ArrowDown", named("A")],
  ["ArrowDown", named("A")],
  ["Home", GROUP],
  ["ArrowUp", GROUP],
  ["End", named("A")],
  ["ArrowLeft", GROUP],
  ["ArrowRight", named("C")],
  ["ArrowUp", GROUP],
  ["ArrowLeft", GROUP],
];

async function inTheList(page: Page): Promise<string[]> {
  await answeredThreads(page, ["A", "B", "C"]);

  const faults = await presses(page, THROUGH);

  faults.push(...same("the closed group", await rowNames(page), [GROUP]));
  faults.push(...(await presses(page, [["ArrowRight", GROUP]])));
  faults.push(...same("the opened group", (await rowNames(page)).length, 4));
  faults.push(...(await presses(page, [[" ", GROUP]])));
  faults.push(...same("the group after Space", await rowNames(page), [GROUP]));
  faults.push(...(await presses(page, [["Enter", GROUP]])));
  faults.push(...same("the group after Enter", (await rowNames(page)).length, 4));

  faults.push(
    ...(await presses(page, [
      ["End", named("A")],
      [" ", named("A")],
    ])),
  );

  await untilOpen(page, "A");

  faults.push(
    ...(await presses(page, [
      ["ArrowUp", named("B")],
      ["Enter", "Message"],
    ])),
  );

  await untilOpen(page, "B");

  return faults;
}

async function removing(page: Page): Promise<string[]> {
  await answeredThreads(page, ["A", "B", "C"]);
  await threadRow(page, "C").click();

  const faults = await presses(page, [["Delete", named("B")]]);

  faults.push(...same("the rows", (await rowNames(page)).slice(1), [named("B"), named("A")]));
  faults.push(...(await presses(page, [["ArrowDown", named("A")]])));
  await page.keyboard.press("ControlOrMeta+Backspace");
  await settle(page);
  faults.push(...same("the rows at the end", (await rowNames(page)).slice(1), [named("B")]));
  await page.keyboard.press("F2");
  await page.getByRole("alertdialog", { name: "Rename thread" }).waitFor();
  await page.keyboard.press("Escape");
  await untilFocused(page, named("B"));

  return faults;
}

async function byMouse(page: Page): Promise<string[]> {
  await answeredThreads(page, ["A", "B"]);
  await threadRow(page, "A").click();
  await untilOpen(page, "A");
  await settle(page);

  const byClick = await focusedIn(page);

  await threadRow(page, "B").dblclick();
  await untilOpen(page, "B");
  await settle(page);

  return [
    ...same("the focus after a click", byClick, named("A")),
    ...same("the focus after a double click", await focusedIn(page), "Message"),
  ];
}

async function walking(page: Page): Promise<string[]> {
  await answeredThreads(page, ["A", "B", "C"]);

  const faults: string[] = [];

  const walk = async (key: string, title: string, focus: string): Promise<void> => {
    await page.keyboard.press(key);
    await untilOpen(page, title);
    await settle(page);
    faults.push(...same(`the focus after ${key} to ${title}`, await focusedIn(page), focus));
  };

  await messageOf(page).focus();
  await walk("Control+PageDown", "B", "Message");
  await walk("Control+PageDown", "A", "Message");
  await walk("Control+PageDown", "C", "Message");
  await walk("Control+PageUp", "A", "Message");
  await walk("Control+Tab", "C", "Message");
  await walk("Control+Tab", "A", "Message");
  await threadRow(page, "B").click();
  await walk("Control+Tab", "A", named("A"));
  await walk("Control+PageUp", "B", named("B"));

  return faults;
}

async function thereAndBack(page: Page): Promise<string[]> {
  await answeredThreads(page, ["A", "B"]);
  await messageOf(page).fill("half");

  const faults = await presses(page, [
    [COMMAND_B, named("B")],
    [COMMAND_B, "Message"],
  ]);

  await page.keyboard.press("F2");
  await threadRow(page, "B").click();
  await page.keyboard.press("Delete");

  const dialog = page.getByRole("alertdialog");

  await dialog.waitFor();

  for (const key of [COMMAND_B, "Control+Tab", "Control+PageDown", "Control+PageUp"]) {
    await page.keyboard.press(key);
    await settle(page);
    faults.push(...same(`the focus after ${key} in a dialog`, await focusedIn(page), "Cancel"));
  }

  await page.keyboard.press("Escape");
  await untilOpen(page, "B");

  return faults;
}

const CASES: Case[] = [
  { name: "arrows, Space and Enter", play: inTheList },
  { name: "Delete, Cmd+Backspace and F2", play: removing },
  { name: "a click and a double click", play: byMouse },
  { name: "walking", play: walking },
  { name: "Cmd+B", play: thereAndBack },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
