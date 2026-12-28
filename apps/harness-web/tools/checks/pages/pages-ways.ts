import { cpSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { config } from "../../cargo-args";
import { openPage, startApp } from "../app";
import { type Door, openDoor } from "../support/pages/door";
import { openLarge, showPage } from "../support/pages/shown";
import { same } from "../support/threads";

type Watched = Window & { said: string[] };

const HOSTILE = join(config.root, "tests", "embedding", "hostile.js");
const NAMES = /^ {2}(\w+): \(\) =>/gm;
const HELD_BY_THE_APP = /^(preconnect|loose|shade|nested\w*)$/;
const LATE_MS = 2_000;
const LONGEST_MS = 10_000;

async function waysOf(): Promise<string[]> {
  const text = await Bun.file(HOSTILE).text();
  const names = [...text.matchAll(NAMES)].map(([, name = ""]) => name);

  return names.filter((name) => !HELD_BY_THE_APP.test(name));
}

function listen(): void {
  const watched = window as unknown as Watched;

  watched.said = [];
  addEventListener("message", ({ data }) => watched.said.push(String(data)));
}

async function tryAll(page: Page, address: string, { door, ways }: Tried): Promise<string[]> {
  const folder = address.slice(0, address.lastIndexOf("/") + 1);

  await page.evaluate(
    ({ all, end }) => {
      (window as unknown as Watched).said = [];

      for (const way of all) {
        const frame = document.createElement("iframe");

        frame.sandbox.add("allow-scripts", "allow-forms");
        frame.src = `${end.address}#${way}|${end.door}|${end.folder}`;
        document.body.append(frame);
      }
    },
    { all: ways, end: { address, folder, door: door.address } },
  );

  await page.waitForFunction(
    (all) => all.every((way) => (window as unknown as Watched).said.includes(way)),
    ways,
    { timeout: LONGEST_MS },
  );

  await page.waitForTimeout(LATE_MS);

  return page.evaluate(() => {
    const told = (window as unknown as Watched).said;

    return told.filter((line) => /worked|^referrer .|^drawn$/.test(line));
  });
}

type Tried = { door: Door; ways: string[] };

export async function check(browser: Browser): Promise<string[]> {
  const door = await openDoor();
  const tried = { door, ways: await waysOf() };

  const app = await startApp({
    prepare: ({ folder }) => {
      cpSync(HOSTILE, join(folder, "hostile.js"));
      cpSync(join(HOSTILE, "..", "leaves.svg"), join(folder, "leaves.svg"));
    },
  });

  const { page, close } = await openPage(browser, app, { before: listen });
  const home = page.url();

  try {
    const kept = await showPage(page, app, "<!doctype html><body><script src=hostile.js></script>");
    const inReply = await tryAll(page, kept, tried);
    const large = await tryAll(page, await openLarge(page), tried);

    return [
      ...same("what a page in a reply reached", inReply, []),
      ...same("what a page opened large reached", large, ["drawn"]),
      ...same("who came to the door", door.came, []),
      ...same("the address of the window", page.url(), home),
      ...same(
        "the message box",
        await page.getByRole("textbox", { name: "Message" }).inputValue(),
        "",
      ),
    ];
  } finally {
    await close();
    await app.stop();
    door.close();
  }
}
