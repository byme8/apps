import type { Page } from "../../../web/node_modules/@playwright/test";
import { type Look, say, type Start } from "../../checks/app";
import { panelOf, settle } from "../../checks/support/acting";
import { SMALLEST } from "../../checks/support/together/acting";
import { buildTree } from "../../checks/support/together/real";
import { messageOf, newThread, threadRow } from "../../checks/support/threads";
import type { Subject } from "../../pictures/subjects";
import type { Scene } from "../../snapshots";

type Play = (page: Page) => Promise<void>;
type Drawn = { play: Play; subject?: Subject; look?: Look; start?: Start };

const WIDE = { width: 1200, height: 800 };
const STEPS = 8;

function cardOf(page: Page, title: string) {
  return page.locator("[data-card]").filter({ has: page.getByText(title, { exact: true }) });
}

async function switchOn(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Apparatus" }).click();
  await page.mouse.move(0, 0);
  await settle(page);
}

type Begun = { title: string; scenario: string; mark: string };

async function begin(page: Page, { title, scenario, mark }: Begun): Promise<void> {
  await newThread(page);
  await say(page, `${title}\n${scenario}`);
  await threadRow(page, `${title}, Fake agent, ${mark}`).waitFor();
}

async function board(page: Page): Promise<void> {
  await buildTree(page);
  await begin(page, { title: "Fix the login page", scenario: "permissions", mark: "Permission" });
  await begin(page, { title: "Slow start", scenario: "error", mark: "Failed" });
  await begin(page, { title: "Find the exporter", scenario: "sub-agents-states", mark: "Working" });
  await newThread(page);
  await switchOn(page);
  await page.getByTestId("board").waitFor();
}

function onBoard(act: Play): Play {
  return async (page) => {
    await board(page);
    await act(page);
    await settle(page);
  };
}

async function few(page: Page): Promise<void> {
  await say(page, "Fix the login page\npermissions");
  await panelOf(page).waitFor();
  await switchOn(page);
  await page.getByTestId("board").waitFor();
}

async function drag(page: Page): Promise<void> {
  await cardOf(page, "Slow start").scrollIntoViewIfNeeded();
  await settle(page);

  const from = await cardOf(page, "Slow start").boundingBox();
  const to = await page.locator("[data-column=done]").boundingBox();

  if (!from || !to) {
    throw new Error("The card or the column is not there.");
  }

  await page.mouse.move(from.x + 30, from.y + 15);
  await page.mouse.down();
  await page.mouse.move(from.x + 60, from.y + 40, { steps: STEPS });
  await page.mouse.move(to.x + to.width / 2, from.y + 80, { steps: STEPS });
}

async function openOne(page: Page): Promise<void> {
  await cardOf(page, "Fix the login page").locator("[data-opens]").click();
  await panelOf(page).waitFor();
}

const DRAWN: Record<string, Drawn> = {
  board: { play: board },
  "board-hover": { play: onBoard((page) => cardOf(page, "Slow start").hover()) },
  "board-drag": { play: onBoard(drag) },
  "board-card": { play: onBoard(openOne) },
  "board-main": {
    play: onBoard(async (page) => {
      await page.getByRole("button", { name: "Conversation", exact: true }).click();
      await messageOf(page).waitFor();
    }),
  },
  "board-threads": {
    play: async (page) => {
      await few(page);
      await page.getByRole("button", { name: "Threads", exact: true }).click();
      await page.mouse.move(WIDE.width, WIDE.height);
      await settle(page);
    },
  },
  "board-empty": { play: switchOn },
  "board-small": { look: SMALLEST, play: few },
};

export const scenes: Scene[] = Object.entries(DRAWN).flatMap(([name, drawn]) => {
  const light: Scene = { name, appearance: "light", subject: "window", look: WIDE, ...drawn };

  return [light, { ...light, name: `${name}-dark`, appearance: "dark" }];
});
