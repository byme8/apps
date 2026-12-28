import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  differs,
  drag,
  dragOver,
  type Played,
  playStubbed,
  ROWS,
  rowNamed,
  rowsIn,
  SMALLEST,
  stateOf,
  turn,
  twoGroups,
} from "../support/together/acting";
import type { Core } from "../support/together/core";

async function refused(page: Page, core: Core): Promise<string[]> {
  const faults: string[] = [];

  for (const [from, to] of [
    ["Plan", "Prices"],
    ["Notes", "Plan"],
    ["Plan", "Release"],
    ["Icons", "shop"],
    ["Release", "Basket"],
    ["Icons", "Icons"],
  ] as const) {
    await drag(page, from, to);
    faults.push(...differs(`${from} on ${to}`, await rowsIn(page), ROWS));
  }

  const count = core.heard("move").length + core.heard("moveGroup").length;

  return [
    ...faults,
    ...differs("moves told", count, 0),
    ...differs("opened", core.heard("open"), []),
  ];
}

async function escaped(page: Page, core: Core): Promise<string[]> {
  await dragOver(page, rowNamed(page, "Icons"), rowNamed(page, "Basket"));

  const ring = await rowNamed(page, "Basket").evaluate((row) => getComputedStyle(row).boxShadow);
  const dimmed = await rowNamed(page, "shop").evaluate((row) => getComputedStyle(row).opacity);

  await page.keyboard.press("Escape");
  await turn(page);

  const left = await rowNamed(page, "shop").evaluate((row) => getComputedStyle(row).opacity);

  await page.mouse.up();
  await turn(page);

  const rows = await rowsIn(page);
  const opened = core.heard("open").length;

  await rowNamed(page, "Fonts").click();
  await turn(page);

  return [
    ...(ring === "none" ? ["the target has no ring"] : []),
    ...differs("a row that takes nothing", dimmed, "0.4"),
    ...differs("after Escape", [left, rows, opened], ["1", ROWS, 0]),
    ...differs("the next click", core.heard("open").length, 1),
  ];
}

async function small(page: Page): Promise<string[]> {
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await drag(page, "Notes", "Release");

  const rows = await rowsIn(page);

  await dragOver(page, rowNamed(page, "Plan"), rowNamed(page, "Checkout"));
  await page.keyboard.press("Escape");
  await turn(page);
  await page.mouse.up();
  await turn(page);

  const isThere = (await page.getByRole("tree").count()) === 1;

  return [
    ...differs("the rows", rows, ROWS.replace("3 Notes | 4 Prices", "2 Notes | 3 Prices")),
    ...(isThere ? [] : ["Escape in a drag closed the threads"]),
  ];
}

async function whileSearching(page: Page, core: Core): Promise<string[]> {
  await page.getByLabel("Search threads").click();
  await page.keyboard.type("n");
  await turn(page);

  await dragOver(
    page,
    rowNamed(page, "Checkout").or(rowNamed(page, "Release")).first(),
    rowNamed(page, "Icons"),
  );

  await page.keyboard.press("Escape");
  await turn(page);
  await page.mouse.up();
  await turn(page);

  return differs("the search after Escape in a drag", core.state.search, "n");
}

async function toEdge(page: Page): Promise<string[]> {
  const tree = page.getByRole("tree");
  const box = await tree.boundingBox();
  const from = await rowNamed(page, "Row 2").boundingBox();

  if (!box || !from) {
    return ["no list"];
  }

  await page.mouse.move(from.x + 40, from.y + 10);
  await page.mouse.down();
  await page.mouse.move(from.x + 50, from.y + 20);
  await page.mouse.move(box.x + 50, box.y + box.height - 16, { steps: 4 });
  await page.waitForTimeout(900);

  const moved = await tree.evaluate((element) => element.scrollTop);

  const under = await page.evaluate(
    ([x, y]) => document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-row]")?.dataset.row,
    [box.x + 50, box.y + box.height - 16] as const,
  );

  await page.keyboard.press("Escape");
  await page.mouse.up();

  return [
    ...(moved > 100 ? [] : [`the list moved ${moved} px only`]),
    ...(under ? [] : ["no row below the pointer"]),
  ];
}

const CASES: Played[] = [
  { name: "a place that does not take it", state: twoGroups(), play: refused },
  { name: "Escape in a drag", state: twoGroups(), play: escaped },
  { name: "Escape in a drag of a search", state: twoGroups(), play: whileSearching },
  { name: "the smallest window", state: twoGroups(), look: SMALLEST, play: small },
  {
    name: "a drag to the edge",
    state: stateOf(Array.from({ length: 60 }, (_, at) => ({ id: at + 1, title: `Row ${at + 1}` }))),
    play: toEdge,
  },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
