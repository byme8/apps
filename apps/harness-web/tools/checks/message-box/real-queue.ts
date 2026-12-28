import { writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { allow, panelOf, settle } from "../support/acting";
import { is, sentTo } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { notDrawn, paste, picture, untilTiles } from "../support/files";
import { inRoom, messageOf, newThread, withPage } from "../support/threads";

const FILE = "my notes.txt";
const SEEN = `See @"${FILE}" `;
const CHOOSE = /^Choose what Enter does/;

function button(page: Page, name: string | RegExp): Locator {
  return page.getByRole("button", { name, exact: true });
}

async function waiting(page: Page): Promise<string[]> {
  const rows = page.getByRole("region", { name: /waiting/ }).getByRole("listitem");

  return (await rows.allInnerTexts()).map((text) => text.split("\n")[0]?.trim() ?? "");
}

async function asked(page: Page): Promise<void> {
  await say(page, "permissions");
  await panelOf(page).waitFor();
}

async function queue(page: Page, text: string): Promise<void> {
  await messageOf(page).fill(text);
  await page.keyboard.press("Enter");
  await button(page, "Queue").waitFor({ state: "hidden" });
}

async function inOrder(page: Page, { room }: App): Promise<string[]> {
  await asked(page);
  await queue(page, "One\nthink");
  await queue(page, "Two\nthink");

  const faults = await is("both wait", async () => (await waiting(page)).length, 2);

  await allow(page);
  await allow(page);

  return [
    ...faults,
    ...(await is("each has its turn", () => sentTo(room), [
      "permissions",
      "One\nthink",
      "Two\nthink",
    ])),
    ...(await is("none is left", () => waiting(page), [])),
  ];
}

async function steer(page: Page): Promise<void> {
  await messageOf(page).fill("now");
  await button(page, CHOOSE).click();
  await page.getByRole("menuitemradio", { name: /^Steer: / }).click();
  await button(page, "Steer").waitFor();
}

function steersHere(page: Page, what: string): Promise<string[]> {
  return is(what, () => button(page, "Steer").count(), 1);
}

async function modeIsKept(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await withPage(browser, { room }, async (page) => {
      await asked(page);
      await steer(page);
      await page.keyboard.press("Enter");

      const faults = await is("nothing waits", () => waiting(page), []);

      await newThread(page);
      await asked(page);
      await messageOf(page).fill("more");

      return [...faults, ...(await steersHere(page, "in another thread"))];
    });

    const second = await withPage(browser, { room }, async (page) => {
      await asked(page);
      await messageOf(page).fill("more");

      return steersHere(page, "after a restart");
    });

    return [...first, ...second];
  });
}

async function threeWait(page: Page): Promise<string[]> {
  await asked(page);
  await queue(page, "One\nthink");
  await paste(page, [picture("shot.png")]);
  await untilTiles(page, 1);
  await queue(page, "Two\nthink");
  await messageOf(page).fill("See ");
  await page.keyboard.press("End");
  await page.keyboard.type("@my");
  await page.getByRole("option", { name: /my notes\.txt/ }).waitFor();
  await settle(page);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await button(page, "Edit waiting message 1").click();
  await page.getByRole("textbox", { name: "Waiting message" }).fill("One, changed\nthink");
  await page.keyboard.press("Enter");

  return is("three wait", () => waiting(page), ["One, changed", "Two", SEEN.trim()]);
}

async function goOn(page: Page, { room }: App): Promise<string[]> {
  await page.getByText("3 waiting, held").waitFor();

  const faults = await is("the pictures are counted", () => page.getByText("1 image").count(), 1);

  await button(page, "Send next").click();
  await page.getByText("waiting").waitFor({ state: "detached", timeout: 20_000 });
  await untilIdle(page, "You pointed me to: my notes.txt (found).");

  const shot = page.locator('[data-kind="text"]').getByRole("img", { name: "Image 1" });

  return [
    ...faults,
    ...(await is(
      "all went in order",
      () =>
        sentTo(room)
          .slice(-3)
          .map((one) => one.trim()),
      ["One, changed\nthink", "Two\nthink", SEEN.trim()],
    )),
    ...(await is("its picture went along", async () => notDrawn(shot), 0)),
  ];
}

async function overRestart(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    writeFileSync(join(room.folder, FILE), "notes\n");

    const first = await withPage(browser, { room }, threeWait);
    const second = await withPage(browser, { room, folder: null }, goOn);

    return [...first, ...second];
  });
}

const CASES: Case[] = [{ name: "in order", play: inOrder }];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const [mode, kept] = await Promise.all([modeIsKept(browser), overRestart(browser)]);

  return [
    ...played,
    ...mode.map((fault) => `Steer is remembered: ${fault}`),
    ...kept.map((fault) => `over a restart: ${fault}`),
  ];
}
