import { join } from "node:path";

import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { ANSWER, settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { fieldOf, notDrawn, paste, picture, png, tilesOf, untilTiles } from "../support/files";

type Point = { x: number; y: number };

const SAID = "I clear both in the same place";
const NOTES = "my notes.txt";
const IN_SIDEBAR = { x: 60, y: 400 };

async function files({ room }: App): Promise<string[]> {
  const image = join(room.folder, "shot.png");
  const notes = join(room.folder, NOTES);

  await Bun.write(image, png(80, 60));
  await Bun.write(notes, "notes");

  return [image, notes];
}

async function middleOf(element: Locator): Promise<Point> {
  const { x, y, width, height } = (await element.boundingBox()) ?? {
    x: 0,
    y: 0,
    width: 0,
    height: 0,
  };

  return { x: Math.round(x + width / 2), y: Math.round(y + height / 2) };
}

function highlight(page: Page): Locator {
  return page.locator("[data-dropping]");
}

async function untilTalk(page: Page): Promise<Point> {
  await say(page, "think");
  await untilIdle(page, SAID);

  return middleOf(page.getByTestId("conversation"));
}

function told(at: Point, dropped?: string[]): string {
  return JSON.stringify({ ...at, ...(dropped && { files: dropped }) });
}

function drop(app: App, at: Point, all: string[]): void {
  app.tell(`drag ${told(at, all)}`);
  app.tell(`drop ${told(at, all)}`);
}

async function overAndAway(page: Page, app: App): Promise<string[]> {
  const all = await files(app);
  const middle = await untilTalk(page);

  app.tell(`drag ${told(IN_SIDEBAR, all)}`);
  await settle(page);

  const inSidebar = await highlight(page).count();

  app.tell(`drag ${told(middle)}`);
  await highlight(page).waitFor();

  const isBox = await highlight(page).getByRole("textbox", { name: "Message" }).count();

  app.tell(`drag ${told(await middleOf(fieldOf(page)))}`);
  await settle(page);

  const overBox = await highlight(page).count();

  app.tell("drag-away");
  await highlight(page).waitFor({ state: "detached" });

  return [
    ...(inSidebar === 0 ? [] : ["the box is marked while the files are over the sidebar"]),
    ...(isBox === 1 ? [] : ["something else than the box is marked"]),
    ...(overBox === 1 ? [] : ["the box is not marked while the files are over it"]),
  ];
}

async function dropped(page: Page, app: App): Promise<string[]> {
  const all = await files(app);
  const middle = await untilTalk(page);

  drop(app, IN_SIDEBAR, all);
  await settle(page);
  await untilTiles(page, 0);

  app.tell(`drag ${told(middle, all)}`);
  await highlight(page).waitFor();
  app.tell(`drop ${told(middle, all)}`);
  await highlight(page).waitFor({ state: "detached" });
  await untilTiles(page, 1);

  const missing = await notDrawn(tilesOf(page).locator("img"));
  const isFocused = await fieldOf(page).evaluate((field) => field === document.activeElement);

  return [
    ...(missing === 0 ? [] : ["the dropped picture is not shown"]),
    ...(isFocused ? [] : ["the message has no focus after the drop"]),
  ];
}

async function whileAsked(page: Page, app: App): Promise<string[]> {
  const all = await files(app);
  const middle = await untilTalk(page);

  await say(page, "question");
  await page.getByRole("textbox", { name: ANSWER }).waitFor();
  drop(app, middle, all);
  await fieldOf(page).waitFor();
  await untilTiles(page, 1);

  return [];
}

async function copied(page: Page, app: App): Promise<string[]> {
  const all = await files(app);
  const text = { name: NOTES, type: "text/plain", base64: "" };
  const isTaken = await paste(page, [picture("shot.png"), text]);

  await app.heard("copied files");
  app.tell(`copied ${JSON.stringify({ files: all })}`);
  await untilTiles(page, 1);

  return isTaken ? [] : ["the web view pastes the files too"];
}

async function mentioned(page: Page, app: App): Promise<string[]> {
  const all = await files(app);

  await fieldOf(page).fill("see");
  drop(app, await middleOf(fieldOf(page)), all);
  await untilTiles(page, 1);
  await settle(page);

  const text = await fieldOf(page).inputValue();

  return /^see @"[^"]*my notes\.txt" $/.test(text) ? [] : [`the message reads "${text}"`];
}

const CASES: Case[] = [
  { name: "files over the window", play: overAndAway },
  { name: "a dropped picture", play: dropped },
  { name: "files dropped while a question is asked", play: whileAsked },
  { name: "copied files", play: copied },
  { name: "a dropped text file is mentioned", play: mentioned },
];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
