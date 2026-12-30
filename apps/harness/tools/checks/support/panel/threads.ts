import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { type App, type Room, say, untilIdle } from "../../app";
import { focusedIn, settle } from "../acting";
import { is, WIDE } from "../around";
import {
  count,
  fileOf,
  LINE_300,
  LIST,
  nameOf,
  openList,
  readFiles,
  scrolled,
  scrollTo,
} from "../panel";
import { inRoom, messageOf, newThread, openThread, untilOpen, withPage } from "../threads";

export async function perThread(page: Page, app: App): Promise<string[]> {
  await readFiles(page);
  await openList(page);
  await scrollTo(page, LINE_300);
  await newThread(page);

  const faults = await is("a new thread has none", count(page), 0);

  await say(page, "compacting");
  await untilIdle(page, "I go on with the summary");
  await page.locator('[data-divider="compaction"]').getByRole("button").click();
  await is("the context", count(page), 1);
  await page.keyboard.press("Escape");
  await is("closed", count(page), 0);
  await page.locator('[data-divider="compaction"]').getByRole("button").click();
  await is("the context", count(page), 1);
  await messageOf(page).focus();
  await openThread(page, "Files");

  faults.push(
    ...(await is("the file of the first", () => nameOf(page), fileOf(app, LIST))),
    ...(await is("its place", () => scrolled(page), LINE_300)),
  );

  await messageOf(page).focus();
  await page.keyboard.press("Control+Tab");
  await untilOpen(page, "Compacting");

  const context = page.getByRole("complementary", { name: "Compacted context" });

  faults.push(...(await is("the context of the second", () => context.count(), 1)));
  await settle(page);
  faults.push(...(await is("the focus after a switch", () => focusedIn(page), "Message")));

  return faults;
}

export async function afterRestart(browser: Browser): Promise<string[]> {
  return inRoom(async (room: Room) => {
    await withPage(browser, { room, look: WIDE }, async (page) => {
      await readFiles(page);
      await openList(page);

      return [];
    });

    return withPage(browser, { room, folder: null, look: WIDE }, async (page) => {
      await untilOpen(page, "Files");
      await settle(page);

      return is("closed after a restart", count(page), 0);
    });
  });
}
