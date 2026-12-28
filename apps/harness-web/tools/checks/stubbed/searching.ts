import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  differs,
  type Played,
  playStubbed,
  onRow,
  rowsIn,
  SMALLEST,
  turn,
  twoGroups,
} from "../support/together/acting";
import type { Core } from "../support/together/core";

async function searches(page: Page, core: Core): Promise<string[]> {
  await page.getByLabel("Search threads").click();
  await page.keyboard.type("on");

  const rows = await rowsIn(page);
  const found = page.getByLabel("Search threads");
  const first = await found.getAttribute("aria-activedescendant");

  await page.keyboard.press("ArrowDown");

  const second = await found.getAttribute("aria-activedescendant");

  await page.keyboard.press("Enter");
  await turn(page);

  return [
    ...differs("the rows", rows, "1 list | 2 Icons | 1 shop | 2 Fonts"),
    ...differs("the found rows", [first, second], ["t:5", "t:6"]),
    ...differs("opened", core.heard("open"), [{ kind: "open", thread: 6 }]),
    ...differs("the search", core.state.search, ""),
    ...(await onRow(page, "Message")),
  ];
}

async function leavesSearch(page: Page, core: Core): Promise<string[]> {
  await page.getByLabel("Search threads").click();
  await page.keyboard.type("nowhere");
  await page.getByText("No threads found").waitFor();
  await page.keyboard.press("Escape");
  await turn(page);

  const search = core.state.search;
  const isKept = await onRow(page, "Search threads");

  await page.keyboard.press("Escape");
  await turn(page);

  return [...differs("the search", search, ""), ...isKept, ...(await onRow(page, "Message"))];
}

async function typesFast(page: Page, core: Core): Promise<string[]> {
  await page.getByLabel("Search threads").click();
  await page.keyboard.type("icons", { delay: 0 });
  await page.keyboard.press("Enter");
  await turn(page);
  await turn(page);

  return differs("opened", core.heard("open"), [{ kind: "open", thread: 5 }]);
}

async function small(page: Page, core: Core): Promise<string[]> {
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await page.getByLabel("Search threads").click();
  await page.keyboard.type("ico");
  await turn(page);
  await page.keyboard.press("Escape");
  await turn(page);

  const isOver = (await page.getByRole("tree").count()) === 1;

  await page.keyboard.press("Escape");
  await turn(page);

  const isClosed = (await page.getByRole("tree").count()) === 0;

  return [
    ...differs("the search", core.state.search, ""),
    ...differs("the first Escape keeps the threads", isOver, true),
    ...differs("the second closes them", isClosed, true),
  ];
}

const CASES: Played[] = [
  { name: "a search", state: twoGroups(), play: searches },
  { name: "leaving a search", state: twoGroups(), play: leavesSearch },
  { name: "a fast search", state: twoGroups(), play: typesFast },
  { name: "the smallest window", state: twoGroups(), look: SMALLEST, play: small },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
