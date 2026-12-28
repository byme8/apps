import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  choose,
  differs,
  drag,
  focusedName,
  type Played,
  playStubbed,
  ROWS,
  rowsIn,
  turn,
  twoGroups,
} from "../support/together/acting";

type Way = (page: Page) => Promise<void>;
type Move = { name: string; mouse: Way; keys: Way; rows: string; isOn: string };

const MOVES: Move[] = [
  {
    name: "a thread under another",
    mouse: (page) => drag(page, "Icons", "Basket"),
    keys: async (page) => {
      await choose(page, "Icons", "Move under…");
      await page.keyboard.type("bask");
      await page.keyboard.press("Enter");
      await turn(page);
    },
    rows: ROWS.replace("2 Basket | 1 list | 2 Icons", "2 Basket | 3 Icons | 1 list"),
    isOn: "Icons",
  },
  {
    name: "a tree to another group",
    mouse: (page) => drag(page, "Notes", "Checkout"),
    keys: (page) => choose(page, "Notes", "Move to", "Checkout"),
    rows: ROWS.replace(" | 3 Notes | 4 Prices", "").replace(
      "Basket",
      "Basket | 2 Notes | 3 Prices",
    ),
    isOn: "Notes",
  },
  {
    name: "a thread to the top of its group",
    mouse: (page) => drag(page, "Notes", "Release"),
    keys: (page) => choose(page, "Notes", "Move to", "Top level"),
    rows: ROWS.replace("3 Notes | 4 Prices", "2 Notes | 3 Prices"),
    isOn: "Notes",
  },
  {
    name: "a thread to its folder",
    mouse: (page) => drag(page, "Basket", "list"),
    keys: (page) => choose(page, "Basket", "Move to", "Folder group"),
    rows: ROWS.replace("2 Basket | 1 list | 2 Icons", "1 list | 2 Icons | 2 Basket"),
    isOn: "Basket",
  },
  {
    name: "a group down",
    mouse: (page) => drag(page, "Release", "Checkout"),
    keys: (page) => choose(page, "Release", "Move down"),
    rows: ROWS.replace(
      "1 Release | 2 Plan | 3 Notes | 4 Prices | 1 Checkout | 2 Basket",
      "1 Checkout | 2 Basket | 1 Release | 2 Plan | 3 Notes | 4 Prices",
    ),
    isOn: "Release",
  },
  {
    name: "a group up",
    mouse: (page) => drag(page, "Checkout", "Release"),
    keys: (page) => choose(page, "Checkout", "Move up"),
    rows: ROWS.replace(
      "1 Release | 2 Plan | 3 Notes | 4 Prices | 1 Checkout | 2 Basket",
      "1 Checkout | 2 Basket | 1 Release | 2 Plan | 3 Notes | 4 Prices",
    ),
    isOn: "Checkout",
  },
];

async function movedBy(page: Page, way: Way, { rows, isOn }: Move): Promise<string[]> {
  await way(page);

  const [current = ""] = await page.locator('[role="tree"] [tabindex="0"]').allTextContents();

  return [
    ...differs("the rows", await rowsIn(page), rows),
    ...(current.includes(isOn) ? [] : [`the cursor is on "${current}", not on ${isOn}`]),
  ];
}

async function byKeys(page: Page, move: Move): Promise<string[]> {
  const faults = await movedBy(page, move.keys, move);
  const [on] = (await focusedName(page)).split(",");

  return [...faults, ...differs("the focus", on, move.isOn)];
}

async function newGroups(page: Page): Promise<string[]> {
  await choose(page, "Basket", "Move to", "New group…");

  const rows = await rowsIn(page);
  const wanted = `1 New group | 2 Basket | ${ROWS.replace(" | 2 Basket", "")}`;
  const [on] = (await focusedName(page)).split(",");

  return [...differs("the rows", rows, wanted), ...differs("the focus", on, "Basket")];
}

async function checked(page: Page): Promise<string[]> {
  await choose(page, "Basket", "Move to");

  const found = await page
    .getByRole("menuitemcheckbox")
    .evaluateAll((all) =>
      all.map((one) => `${one.textContent} ${one.getAttribute("aria-checked")}`),
    );

  await page.keyboard.press("Escape");
  await turn(page);

  const wasOpen = await page.getByRole("menu").count();

  await page.keyboard.press("Escape");
  await turn(page);

  const [on] = (await focusedName(page)).split(",");

  return [
    ...differs("the groups", found, ["Release false", "Checkout true"]),
    ...(wasOpen > 1 ? ["Escape leaves both menus open"] : []),
    ...differs("the focus", on, "Basket"),
  ];
}

const CASES: Played[] = [
  ...MOVES.flatMap((move): Played[] => [
    {
      name: `${move.name}, by mouse`,
      state: twoGroups(),
      play: (page) => movedBy(page, move.mouse, move),
    },
    { name: `${move.name}, by keys`, state: twoGroups(), play: (page) => byKeys(page, move) },
  ]),
  { name: "a new group with a thread", state: twoGroups(), play: newGroups },
  { name: "the groups in the menu", state: twoGroups(), play: checked },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
