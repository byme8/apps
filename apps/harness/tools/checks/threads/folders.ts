import { mkdirSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { BESIDE, folderRow, inRoom, rowNames, same, threadRow, withPage } from "../support/threads";

const NOWHERE = { folder: null };
const DRAFT = "New thread, Fake agent, Draft";

function made(app: App, name: string): string {
  const folder = join(app.room.root, name);

  mkdirSync(folder, { recursive: true });

  return folder;
}

async function pressAdd(page: Page): Promise<void> {
  await page.getByRole("combobox", { name: /^(Filter by folder|Folders: )/ }).click();
  await page.getByRole("option", { name: "Add folder…" }).click();
}

async function untilAsked(page: Page, folder: string): Promise<void> {
  const name = `What should we build in Folder: ${folder} ?`;

  await page.getByRole("heading", { name }).waitFor();
}

async function add(page: Page, app: App, name: string): Promise<void> {
  await pressAdd(page);
  await app.hear("choose folder");
  app.tell(`folder ${made(app, name)}`);
  await folderRow(page, name).waitFor();
  await settle(page);
}

async function fromNothing(page: Page, app: App): Promise<string[]> {
  const sidebar = page.getByRole("complementary", { name: "Threads" });

  await sidebar.getByText("No threads yet").waitFor();

  const add = sidebar.getByRole("button", { name: "Add folder…" });

  await add.click();
  await app.hear("choose folder");
  app.tell("folder");
  await settle(page);

  const isStill = await sidebar.getByText("No threads yet").isVisible();

  await page.locator("main").getByRole("button", { name: "New thread" }).click();
  await app.hear("choose folder");
  app.tell(`folder ${made(app, "shop")}`);
  await folderRow(page, "shop").waitFor();
  await untilAsked(page, "shop");
  await settle(page);

  return [
    ...same("cancelled, the sidebar is as it was", isStill, true),
    ...same("the rows", await rowNames(page), ["shop, 1", DRAFT]),
  ];
}

async function addsEmpty(page: Page, app: App): Promise<string[]> {
  await page.locator("main").getByRole("button", { name: "New thread" }).click();
  await app.hear("choose folder");
  app.tell(`folder ${made(app, "shop")}`);
  await say(page, "Sell\nunknown");
  await add(page, app, "empty");
  await threadRow(page, "Sell").click();
  await folderRow(page, "empty").waitFor({ state: "detached" });

  return same("the folders", await foldersOf(page), ["shop, 1"]);
}

async function removesEmpty(page: Page): Promise<string[]> {
  const remove = page.getByRole("menuitem", { name: "Remove from sidebar" });

  await folderRow(page, "shop").waitFor();
  await page.getByRole("combobox", { name: "Filter by folder" }).click();
  await page.getByRole("option", { name: "empty" }).click();
  await page.getByText("No threads", { exact: true }).waitFor();
  await folderRow(page, "empty").click({ button: "right" });
  await remove.click();
  await folderRow(page, "empty").waitFor({ state: "detached" });
  await folderRow(page, "shop").click({ button: "right" });

  return same("disabled with a thread", await remove.getAttribute("aria-disabled"), "true");
}

async function staysWithoutThreads(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const start = { room, folder: null, look: BESIDE };
    const added = await withPage(browser, start, addsEmpty);

    return [...added, ...(await withPage(browser, start, removesEmpty))];
  });
}

async function itsMenu(page: Page, app: App): Promise<string[]> {
  await say(page, "Here\nunknown");
  await add(page, app, "shop");
  await say(page, "Sell\nunknown");

  const shop = folderRow(page, "shop");
  const demo = folderRow(page, "harness-demo");

  await shop.click({ button: "right" });
  await page.getByRole("menuitem", { name: "Show only this folder" }).click();
  await demo.waitFor({ state: "detached" });

  const label = await page.getByRole("combobox", { name: "Folders: shop" }).count();

  await shop.focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Show all folders" }).click();
  await demo.click({ button: "right" });
  await page.getByRole("menuitem", { name: "New thread" }).click();
  await untilAsked(page, "harness-demo");
  await shop.hover();
  await page.getByRole("button", { name: "New thread in shop" }).click();
  await untilAsked(page, "shop");
  await settle(page);

  const drafts = (await rowNames(page)).filter((name) => name === DRAFT);

  return [...same("the filter's name", label, 1), ...same("drafts left", drafts.length, 1)];
}

async function foldersOf(page: Page): Promise<string[]> {
  return (await rowNames(page)).filter((name) => /, \d+$/.test(name)).sort();
}

async function threeFolders(page: Page, app: App): Promise<void> {
  await say(page, "Here\nunknown");
  await add(page, app, "shop");
  await say(page, "Sell\nunknown");
  await add(page, app, "third");
  await say(page, "Also\nunknown");
}

async function filtering(page: Page, app: App): Promise<string[]> {
  await threeFolders(page, app);

  const option = (name: string) => page.getByRole("option", { name });

  await page.getByRole("combobox", { name: "Filter by folder" }).click();
  await option("shop").click();
  await settle(page);

  const one = await foldersOf(page);

  await page.getByRole("combobox", { name: "Folders: shop" }).click();
  await option("third").click({ modifiers: ["Shift"] });
  await settle(page);

  const two = await foldersOf(page);

  await page.getByRole("combobox", { name: "Search folders" }).fill("demo");
  await settle(page);
  await page.keyboard.press("Shift+Enter");
  await settle(page);

  const three = await foldersOf(page);

  await page.keyboard.press("Escape");
  await page.reload();
  await page.getByRole("combobox", { name: /^Folders: / }).click();
  await option("All folders").click();
  await settle(page);

  return [
    ...same("one folder", one, ["shop, 1"]),
    ...same("a second by Shift+click", two, ["shop, 1", "third, 1"]),
    ...same("a third by Shift+Enter", three, ["harness-demo, 1", "shop, 1", "third, 1"]),
    ...same("all again", (await foldersOf(page)).length, 3),
    ...same("the filter's name", await page.getByLabel("Filter by folder").count(), 1),
  ];
}

export async function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = [
    { name: "without any folder", start: NOWHERE, look: BESIDE, play: fromNothing },
    { name: "the menu of a folder", play: itsMenu },
    { name: "the filter", play: filtering },
  ];

  const kept = await staysWithoutThreads(browser);

  return [
    ...(await playAll(browser, cases)),
    ...kept.map((fault) => `an added folder over a restart: ${fault}`),
  ];
}
