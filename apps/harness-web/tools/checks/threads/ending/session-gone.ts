import type { Browser } from "../../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../app";
import { settle } from "../../support/acting";
import { sentTo } from "../../support/around";
import { inRoom, openThread, same, withPage } from "../../support/threads";

const FIRST = "What is a walrus?\ngone";
const GONE = "I deleted this conversation. Opening it again will fail.";
const THEN = "think";
const TAKEN = "Sent 2 earlier entries of this conversation to Fake agent.";

export function check(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const before = await withPage(browser, { room }, async (page) => {
      await say(page, FIRST);
      await untilIdle(page, GONE);

      return [];
    });

    const after = await withPage(browser, { room, folder: null }, async (page) => {
      await openThread(page, "What is a walrus?");
      await page.getByText(GONE).waitFor();
      await say(page, THEN);
      await untilIdle(page, "I clear both in the same place");
      await settle(page);

      const alerts = await page.getByRole("alert").count();
      const told = await page.getByText(TAKEN, { exact: true }).count();

      return [
        ...same("the alerts", alerts, 0),
        ...same("the line about what it took along", told, 1),
        ...same("the message", sentTo(room).at(-1), THEN),
      ];
    });

    return [...before, ...after];
  });
}
