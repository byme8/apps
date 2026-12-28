import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { focusedIn, settle, untilFocused } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import {
  folderRow,
  messageOf,
  newThread,
  openThread,
  rowNames,
  same,
  threadRow,
  untilOpen,
} from "../support/threads";

const TOO_LONG = "x".repeat(81);

function titleOf(page: Page, title: string) {
  return page.getByRole("button", { name: `Actions for “${title}”` });
}

async function pick(page: Page, name: string | RegExp): Promise<void> {
  await page.getByRole("menuitem", { name }).click();
}

async function renaming(page: Page): Promise<string[]> {
  const dialog = page.getByRole("alertdialog", { name: "Rename thread" });
  const field = dialog.getByRole("textbox", { name: "Name" });

  await say(page, "Old\nthink real");
  await titleOf(page, "Old").click();
  await pick(page, "Rename…");
  await untilFocused(page, "Name");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Enter");

  const empty = await dialog.getByRole("alert").innerText();

  await field.fill(TOO_LONG);
  await page.keyboard.press("Enter");
  await dialog.getByRole("alert").waitFor();

  const long = await dialog.getByRole("alert").innerText();
  const kept = await field.inputValue();

  await field.fill("Mine");
  await page.keyboard.press("Enter");
  await titleOf(page, "Mine").waitFor();
  await untilIdle(page, "I clear both in the same place");
  await settle(page);

  return [
    ...(empty === "" || empty === long ? [`the sentences are "${empty}" and "${long}"`] : []),
    ...same("the refused name", kept, TOO_LONG),
    ...same("the row at the end of the turn", (await rowNames(page))[1], "Mine, Fake agent"),
  ];
}

async function removing(page: Page): Promise<string[]> {
  const dialog = page.getByRole("alertdialog");

  await say(page, "Busy\nsteps slow");
  await messageOf(page).pressSequentially("unsent");
  await threadRow(page, "Busy").click({ button: "right" });
  await pick(page, "Remove…");
  await untilFocused(page, "Cancel");

  const said = await dialog.innerText();

  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await untilFocused(page, "Cancel");
  await page.keyboard.press("Space");
  await dialog.waitFor({ state: "hidden" });
  await settle(page);

  const focus = await focusedIn(page);

  await page.keyboard.press("Delete");
  await dialog.waitFor();
  await page.mouse.click(5, 5);
  await dialog.waitFor({ state: "hidden" });
  await page.keyboard.press("Delete");
  await dialog.getByRole("button", { name: "Remove" }).focus();
  await page.keyboard.press("Enter");
  await page.locator("main").getByRole("button", { name: "New thread" }).waitFor();

  const words = ["Busy", "still working", "you have not sent"].filter(
    (word) => !said.includes(word),
  );

  return [
    ...words.map((word) => `the question does not say "${word}": ${JSON.stringify(said)}`),
    ...same("the focus after Cancel", focus.startsWith("Busy,"), true),
  ];
}

async function drafts(page: Page): Promise<string[]> {
  const dialog = page.getByRole("alertdialog", { name: "Discard this draft?" });

  await say(page, "Done\nunknown");
  await newThread(page);
  await titleOf(page, "New thread").click();
  await pick(page, "Discard draft");
  await untilOpen(page, "Done");
  await newThread(page);
  await messageOf(page).pressSequentially("why");
  await threadRow(page, "why").hover();
  await page.getByRole("button", { name: "Discard draft why" }).click();
  await dialog.waitFor();

  const said = await dialog.innerText();

  await dialog.getByRole("button", { name: "Discard" }).click();
  await untilOpen(page, "Done");
  await newThread(page);
  await openThread(page, "Done");
  await settle(page);

  return [
    ...same("what is lost", said.includes("Its text is deleted."), true),
    ...same("the rows", (await rowNames(page)).slice(1), ["Done, Fake agent"]),
  ];
}

async function hiddenByFilter(page: Page, app: App): Promise<string[]> {
  await say(page, "Here\nunknown");
  await untilIdle(page, "I am a fake agent");
  await titleOf(page, "Here").click();
  await pick(page, "Copy session id");

  const session = await app.hear("copy");

  await page.getByRole("combobox", { name: "Filter by folder" }).click();
  await page.getByRole("option", { name: "Add folder…" }).click();
  await app.hear("choose folder");
  app.tell(`folder ${app.room.home}`);
  await folderRow(page, "home").waitFor();
  await openThread(page, "Here");
  await folderRow(page, "home").click({ button: "right" });
  await pick(page, "Show only this folder");
  await folderRow(page, "harness-demo").waitFor({ state: "detached" });
  await titleOf(page, "Here").click();
  await pick(page, "Rename…");
  await page.getByRole("textbox", { name: "Name" }).fill("There");
  await page.keyboard.press("Enter");
  await titleOf(page, "There").waitFor();

  return session === "" ? ["no session id was copied"] : [];
}

async function menuKeys(page: Page): Promise<string[]> {
  await say(page, "One\nunknown");
  await untilIdle(page, "I am a fake agent");
  await threadRow(page, "One").click();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menu").waitFor();
  await settle(page);

  const faults: string[] = [];

  for (const [key, wanted] of [
    ["End", "Remove"],
    ["Home", "New thread under this one"],
    ["ArrowDown", "Rename…"],
    ["ArrowDown", "Move to"],
    ["ArrowUp", "Rename…"],
    ["ArrowUp", "New thread under this one"],
    ["ArrowUp", "Remove"],
  ] as const) {
    await page.keyboard.press(key);
    await settle(page);
    faults.push(...same(`the entry after ${key}`, await focusedIn(page), wanted));
  }

  await page.keyboard.press("Tab");
  await page.getByRole("menu").waitFor({ state: "hidden" });

  return faults;
}

const CASES: Case[] = [
  { name: "a name", play: renaming },
  { name: "a removal", play: removing },
  { name: "a draft", play: drafts },
  { name: "a thread that the filter hides", play: hiddenByFilter },
  { name: "the keys of a menu", play: menuKeys },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
