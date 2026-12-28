import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser } from "../../../../web/node_modules/@playwright/test";
import { settle } from "../../support/acting";
import { BESIDE, inRoom, same, withPage } from "../../support/threads";

const GARBAGE = "this is not a database";

const DAMAGED =
  "harness.db was damaged. It was set aside as harness.db.bad, and Harness started a new one.";

const NO_FOLDER = "The folder of Harness cannot be written: ";
const NOT_SAVED = ". Its threads are not shown, and nothing is saved.";

function isNoFolder(said: string): boolean {
  return said.startsWith(NO_FOLDER) && said.endsWith(NOT_SAVED);
}

async function damaged(browser: Browser): Promise<string[]> {
  return inRoom((room) => {
    mkdirSync(room.data);
    writeFileSync(join(room.data, "harness.db"), GARBAGE);

    return withPage(browser, { room }, async (page) => {
      const note = page.getByTestId("note");

      await note.waitFor();

      const said = await note.innerText();

      const isUnderHead = await page
        .getByRole("complementary", { name: "Threads" })
        .getByTestId("note")
        .count();

      await page.getByRole("button", { name: "Hide note" }).click();
      await note.waitFor({ state: "detached" });
      await page.reload();
      await settle(page);

      return [
        ...same("the note", said.trim(), DAMAGED),
        ...same("the note in the sidebar", isUnderHead, 1),
        ...same("the note after Hide and a reload", await note.count(), 0),
        ...same("the file", readFileSync(join(room.data, "harness.db.bad"), "utf8"), GARBAGE),
      ];
    });
  });
}

async function noFolder(browser: Browser): Promise<string[]> {
  return inRoom((room) => {
    writeFileSync(room.data, "");

    return withPage(browser, { room, folder: null, look: BESIDE }, async (page) => {
      const note = page.getByTestId("note");

      await note.waitFor();

      const said = (await note.innerText()).trim();

      await page.setViewportSize({ width: 600, height: 500 });
      await settle(page);

      const inMain = await page.locator("main").getByTestId("note").count();

      return [
        ...(isNoFolder(said) ? [] : [`the note says ${JSON.stringify(said)}`]),
        ...same("the note under the top row without a sidebar", inMain, 1),
      ];
    });
  });
}

export async function check(browser: Browser): Promise<string[]> {
  const found = await damaged(browser);
  const unwritten = await noFolder(browser);

  return [
    ...found.map((fault) => `a damaged database: ${fault}`),
    ...unwritten.map((fault) => `no folder: ${fault}`),
  ];
}
