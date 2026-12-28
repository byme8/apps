import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { inRoom, messageOf, same, threadRow, untilOpen, withPage } from "../support/threads";

const LEAST = 208;
const BOTH = { HARNESS_FAKE_FIRST: "missing", HARNESS_FAKE_SECOND: "ready" };
const UNKNOWN = /This version of Harness does not know the agent/;
const ENDED = "I clear both in the same place";

async function widthOf(page: Page): Promise<number> {
  const sidebar = page.getByRole("complementary", { name: "Threads" });

  return Math.round((await sidebar.boundingBox())?.width ?? 0);
}

async function dragTo(page: Page, x: number): Promise<number> {
  const box = await page.getByRole("separator", { name: "Width of the sidebar" }).boundingBox();

  if (!box) {
    throw new Error("the sidebar has no edge");
  }

  await page.mouse.move(box.x, 400);
  await page.mouse.down();
  await page.mouse.move(x, 400, { steps: 4 });
  await page.mouse.up();
  await settle(page);

  return widthOf(page);
}

async function width(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    let wide = 0;

    const dragged = await withPage(browser, { room }, async (page) => {
      await say(page, "A\nthink");
      await untilIdle(page, ENDED);

      const least = await dragTo(page, 20);

      wide = await dragTo(page, 340);

      return [
        ...same("the least width", least, LEAST),
        ...same("the sidebar is wider", wide > 330 && wide < 350, true),
      ];
    });

    const again = await withPage(browser, { room, folder: null }, async (page) => {
      await untilOpen(page, "A");

      return same("the width after a restart", await widthOf(page), wide);
    });

    return [...dragged, ...again];
  });
}

async function unknownAgent(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    await withPage(browser, { room, env: BOTH }, async (page) => {
      await say(page, "Second\nthink");
      await untilIdle(page, ENDED);

      return [];
    });

    return withPage(browser, { room }, async (page) => {
      const row = threadRow(page, "Second");

      await row.and(page.locator('[aria-disabled="true"]')).waitFor();
      await messageOf(page).fill("a draft");
      await row.click({ force: true });
      await settle(page);

      const selected = await row.getAttribute("aria-selected");
      const says = (await row.getAttribute("data-tip")) ?? "";

      await row.focus();
      await page.keyboard.press("Delete");
      await row.waitFor({ state: "detached" });

      return [
        ...same("the row is selected", selected, "false"),
        ...same("the row says why", UNKNOWN.test(says), true),
        ...same("the draft", await messageOf(page).inputValue(), "a draft"),
      ];
    });
  });
}

export async function check(browser: Browser): Promise<string[]> {
  const wide = await width(browser);
  const unknown = await unknownAgent(browser);

  return [
    ...wide.map((fault) => `the width: ${fault}`),
    ...unknown.map((fault) => `an unknown agent: ${fault}`),
  ];
}
