import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { choose, differs, goTo, rowNamed, rowsIn } from "../support/together/acting";
import {
  buildTree,
  dialogOf,
  overRestart,
  PLAN,
  press,
  SETTLE,
  showSettled,
  showThreads,
  TREE,
  untilHeld,
  untilResting,
  untilRows,
  useInTurn,
} from "../support/together/real";
import { openThread, threadRow } from "../support/threads";

const LEVEL_1 = "Exporter for the monthly tables";
const LEVEL_2 = "Columns of the exported tables";
const LEVEL_3 = "Widths of the narrow columns";
const LEVEL_4 = "Rounding of the shown prices";
const LEVEL_5 = "Edge cases of the rounding";

const DEEP = [PLAN, LEVEL_1, LEVEL_2, LEVEL_3, LEVEL_4, LEVEL_5];
const FOLDER = "1 harness-demo";
const BY_USE = "1 Columns | 1 Widths | 1 Round the prices";

function chain(titles: string[]): string {
  return [FOLDER, ...titles.map((title, at) => `${at + 2} ${title}`)].join(" | ");
}

async function threeWays(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await useInTurn(page, ["Round the prices", "Widths", "Columns"]);
  await rowNamed(page, "Columns").hover();
  await page.getByRole("button", { name: "Settle Columns" }).click();
  await untilHeld(page, 1);
  await choose(page, "Widths", "Settle");
  await untilHeld(page, 2);
  await goTo(page, "Round the prices");
  await page.keyboard.press(SETTLE);
  await untilHeld(page, 3);

  const left = TREE.replace(" | 4 Columns | 4 Widths", "").replace(" | 4 Round the prices", "");

  faults.push(...(await untilRows(page, left)));
  await showSettled(page);

  const settled = await rowsIn(page);

  await page.getByLabel("Search threads").fill("wid");
  faults.push(...(await untilRows(page, "1 Widths", "the found ones")));
  await page.getByLabel("Search threads").fill("");
  await rowNamed(page, "Round the prices").click({ button: "right" });
  await page.getByRole("menuitem", { name: "Bring back" }).click();
  faults.push(...(await untilRows(page, "1 Columns | 1 Widths", "the settled that are left")));
  await showThreads(page);

  const back = left.replace("3 Release notes", "3 Release notes | 4 Round the prices");

  return [
    ...faults,
    ...differs("the settled, last used first", settled, BY_USE),
    ...(await untilRows(page, back, "the rows after one is brought back")),
  ];
}

async function deepOne(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\ntree-deep`);

  const faults = await untilRows(page, chain(DEEP), "six levels");

  await untilResting(page);
  await choose(page, LEVEL_2, "Settle…");

  const said = await dialogOf(page).innerText();

  await press(page, "Settle only this one");

  const without = chain([PLAN, LEVEL_1, LEVEL_3, LEVEL_4, LEVEL_5]);

  return [
    ...faults,
    ...differs("the title", said.includes("Settle this thread?"), true),
    ...differs("the count", said.includes("3 threads below it stay"), true),
    ...(await untilRows(page, without, "without the one in the middle")),
  ];
}

async function deepAll(page: Page): Promise<string[]> {
  const without = chain([PLAN, LEVEL_1, LEVEL_3, LEVEL_4, LEVEL_5]);
  const faults = await untilRows(page, without, "without the one in the middle");

  await showSettled(page);
  await rowNamed(page, LEVEL_2).hover();
  await page.getByRole("button", { name: `Bring back ${LEVEL_2}` }).click();
  await page.getByText("Nothing is settled.").waitFor();
  await showThreads(page);
  faults.push(...(await untilRows(page, chain(DEEP), "brought back to its place")));

  await choose(page, PLAN, "Settle…");
  await press(page, "Settle all 6");
  await page.getByText("All threads are settled.").waitFor();
  await untilHeld(page, 6);
  await page.locator("main").getByRole("button", { name: "New thread" }).waitFor();
  await showSettled(page);
  await rowNamed(page, LEVEL_4).click({ button: "right" });
  await page.getByRole("menuitem", { name: "Bring back" }).click();
  await untilHeldInView(page, 4);
  await showThreads(page);
  faults.push(...(await untilRows(page, chain([LEVEL_4, LEVEL_5]), "a part of the tree")));

  await showSettled(page);
  await rowNamed(page, PLAN).click({ button: "right" });
  await page.getByRole("menuitem", { name: "Bring back" }).click();
  await page.getByText("Nothing is settled.").waitFor();
  await showThreads(page);

  return [...faults, ...(await untilRows(page, chain(DEEP), "the whole tree again"))];
}

async function untilHeldInView(page: Page, count: number): Promise<void> {
  await page.getByRole("treeitem").nth(count).waitFor({ state: "detached" });
}

async function refusal(page: Page): Promise<[string | null, string | null]> {
  const button = page.getByRole("button", { name: `Settle ${LEVEL_5}` });

  await rowNamed(page, LEVEL_5).hover();

  const why = await button.getAttribute("data-tip");
  const isRefused = await button.getAttribute("aria-disabled");

  await button.click({ force: true });
  await settle(page);

  return [why, isRefused];
}

async function atWork(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\ntree-deep`);

  const faults = await untilRows(page, chain(DEEP), "six levels");

  await untilResting(page);
  await openThread(page, LEVEL_5);
  await say(page, "steps slow");
  await threadRow(page, `${LEVEL_5}, Fake agent, Working`).waitFor();
  await openThread(page, PLAN);
  await goTo(page, LEVEL_5);
  await page.keyboard.press(SETTLE);
  await settle(page);

  const refused = await refusal(page);
  const isAsked = await dialogOf(page).count();

  await choose(page, LEVEL_1, "Settle…");

  const listed = await dialogOf(page).getByRole("listitem").allInnerTexts();
  const said = await dialogOf(page).innerText();

  await press(page, "Settle 4");
  await untilHeld(page, 4);

  return [
    ...faults,
    ...differs("why", refused, ["Can be settled when its agent has finished.", "true"]),
    ...differs("asked", isAsked, 0),
    ...differs("the state in the list", listed.at(-1)?.endsWith("working"), true),
    ...differs("working ones stay", said.includes("Working ones stay here."), true),
    ...(await untilRows(page, chain([PLAN, LEVEL_5]), "the working one below the nearest")),
  ];
}

const CASES: Case[] = [
  { name: "three ways, the view and back", play: threeWays },
  { name: "one at work in a tree", play: atWork },
];

export const engines = [webkit];

export async function check(browser: Browser): Promise<string[]> {
  const deep = await overRestart(browser, { before: deepOne, after: deepAll });

  return [...(await playAll(browser, CASES)), ...deep.map((fault) => `a deep tree: ${fault}`)];
}
