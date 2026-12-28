import { closeSync, openSync, renameSync, rmSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { type Room, say, untilIdle } from "../../app";
import {
  BESIDE,
  inRoom,
  messageOf,
  NEW,
  rowNames,
  same,
  until,
  untilOpen,
  withPage,
} from "../../support/threads";

const OPENING = "Harness is opening its saved threads.";
const ANSWER = "I am a fake agent";

function hold({ data }: Room): () => void {
  const lock = join(data, "harness.db.lock");
  const pipe = join(data, "pipe");

  rmSync(lock);
  Bun.spawnSync(["mkfifo", "-m", "600", lock]);

  return () => {
    renameSync(lock, pipe);
    closeSync(openSync(pipe, "r"));
  };
}

async function whileOpening(page: Page, release: () => void): Promise<string[]> {
  const threads = page.getByRole("complementary", { name: "Threads" });
  const button = threads.getByRole("button", { name: NEW, exact: true });

  await button.waitFor();

  const early = await page.getByTestId("note").count();
  const isOff = await button.isDisabled();

  await page.getByTestId("note").getByText(OPENING).waitFor();

  const rows = await page.getByRole("treeitem").count();
  const isStillOff = await button.isDisabled();

  await page.getByRole("button", { name: "Hide note" }).waitFor();
  release();
  await untilOpen(page, "Kept");
  await page.getByText(ANSWER).waitFor();
  await messageOf(page).waitFor();
  await until(async () => (await page.getByTestId("note").count()) === 0, "the note goes");

  return [
    ...same("the notes before a second is over", early, 0),
    ...same("New thread is off at first", isOff, true),
    ...same("New thread is off with the note", isStillOff, true),
    ...same("the rows meanwhile", rows, 0),
    ...same("New thread is off at the end", await button.isDisabled(), false),
    ...same("the rows at the end", (await rowNames(page)).length, 2),
  ];
}

export function check(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    await withPage(browser, { room }, async (page) => {
      await say(page, "Kept\nunknown");
      await untilIdle(page, ANSWER);

      return [];
    });

    const release = hold(room);

    return withPage(browser, { room, folder: null, look: BESIDE }, (page) => {
      return whileOpening(page, release);
    });
  });
}
