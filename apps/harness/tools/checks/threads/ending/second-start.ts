import { mkdirSync } from "node:fs";
import { join } from "node:path";

import type { Browser } from "../../../../web/node_modules/@playwright/test";
import { settle } from "../../support/acting";
import {
  BESIDE,
  inRoom,
  messageOf,
  rowNames,
  same,
  startAgain,
  withPage,
} from "../../support/threads";

const HANGS =
  "Harness is already open but does not answer. " +
  "Its threads are not shown here, and nothing is saved.";

async function comesForward(browser: Browser): Promise<string[]> {
  return inRoom((room) => {
    return withPage(browser, { room }, async (page, app) => {
      await messageOf(page).pressSequentially("first");

      const plain = await startAgain({ folder: null }, room);

      await app.hear("come_forward");
      await settle(page);

      const rows = await rowNames(page);
      const other = join(room.root, "other");

      mkdirSync(other);

      const wanting = await startAgain({ folder: other }, room);

      await app.hear("come_forward");
      await page.getByRole("heading", { name: /build in Folder: other \?$/ }).waitFor();

      return [
        ...same("the end of a plain one", plain, { code: 0, said: "" }),
        ...same("the rows after a plain one", rows.length, 2),
        ...same("the end of one with a folder", wanting, { code: 0, said: "" }),
      ];
    });
  });
}

async function firstHangs(browser: Browser): Promise<string[]> {
  return inRoom((room) => {
    return withPage(browser, { room }, async (page, first) => {
      await messageOf(page).pressSequentially("first");
      await settle(page);
      process.kill(first.pid, "SIGSTOP");

      try {
        const alone = { room, folder: null, look: BESIDE };

        return await withPage(browser, alone, async (second) => {
          await second.getByText(HANGS).waitFor();

          return same("the rows", await second.getByRole("treeitem").count(), 0);
        });
      } finally {
        process.kill(first.pid, "SIGCONT");
      }
    });
  });
}

export async function check(browser: Browser): Promise<string[]> {
  const forward = await comesForward(browser);
  const alone = await firstHangs(browser);

  return [...forward, ...alone.map((fault) => `the first one hangs: ${fault}`)];
}
