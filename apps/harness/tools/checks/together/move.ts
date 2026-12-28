import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import {
  choose,
  differs,
  drag,
  dragOver,
  rowNamed,
  rowsIn,
  turn,
} from "../support/together/acting";
import {
  answered,
  buildTree,
  dialogOf,
  overRestart,
  PLAN,
  tellAll,
  untilResting,
  untilRows,
} from "../support/together/real";
import { inRoom, newThread, openThread, withPage } from "../support/threads";

type Way = (page: Page) => Promise<void>;
type Move = { what: string; mouse: Way; keys: Way; rows: string };

const LOGIN = "Fix the login page";
const LOOSE = `1 harness-demo | 2 ${LOGIN}`;
const NEWCOMER = "Newcomer";

async function under(page: Page, title: string, search: string): Promise<void> {
  await choose(page, title, "Move under…");
  await page.keyboard.type(search);
  await page.keyboard.press("Enter");
}

async function naming(page: Page, title: string): Promise<void> {
  await choose(page, title, "Move to", "New group…");
  await dialogOf(page).getByLabel("Name").fill("Later");
  await page.keyboard.press("Enter");
  await dialogOf(page).waitFor({ state: "hidden" });
}

const MOVES: Move[] = [
  {
    what: "a thread under another",
    mouse: (page) => drag(page, LOGIN, "Columns"),
    keys: (page) => under(page, LOGIN, "colu"),
    rows: [
      "1 Checkout",
      `1 Release | 2 ${PLAN} | 3 Exporter | 4 Columns | 5 ${LOGIN} | 4 Widths`,
      "3 Release notes | 4 Round the prices",
    ].join(" | "),
  },
  {
    what: "a whole tree to an own group",
    mouse: (page) => drag(page, "Exporter", "Checkout"),
    keys: (page) => choose(page, "Exporter", "Move to", "Checkout"),
    rows: [
      `1 Checkout | 2 Exporter | 3 Columns | 4 ${LOGIN} | 3 Widths`,
      `1 Release | 2 ${PLAN} | 3 Release notes | 4 Round the prices`,
    ].join(" | "),
  },
  {
    what: "a thread to the top level",
    mouse: (page) => drag(page, "Columns", "Checkout"),
    keys: (page) => choose(page, "Columns", "Move to", "Top level"),
    rows: [
      `1 Checkout | 2 Columns | 3 ${LOGIN} | 2 Exporter | 3 Widths`,
      `1 Release | 2 ${PLAN} | 3 Release notes | 4 Round the prices`,
    ].join(" | "),
  },
  {
    what: "a thread into a new group",
    mouse: (page) => naming(page, LOGIN),
    keys: (page) => naming(page, LOGIN),
    rows: [
      "1 Checkout | 2 Exporter | 3 Widths | 2 Columns",
      `1 Release | 2 ${PLAN} | 3 Release notes | 4 Round the prices`,
      `1 Later | 2 ${LOGIN}`,
    ].join(" | "),
  },
  {
    what: "a thread to its folder",
    mouse: (page) => choose(page, LOGIN, "Move to", "Folder group"),
    keys: (page) => choose(page, LOGIN, "Move to", "Folder group"),
    rows: [
      "1 Checkout | 2 Exporter | 3 Widths | 2 Columns",
      `1 Release | 2 ${PLAN} | 3 Release notes | 4 Round the prices`,
      "1 Later",
      `${LOOSE}`,
    ].join(" | "),
  },
  {
    what: "another to its folder",
    mouse: (page) => drag(page, "Columns", "harness-demo"),
    keys: (page) => choose(page, "Columns", "Move to", "Folder group"),
    rows: [
      "1 Checkout | 2 Exporter | 3 Widths",
      `1 Release | 2 ${PLAN} | 3 Release notes | 4 Round the prices`,
      "1 Later",
      `1 harness-demo | 2 ${LOGIN} | 2 Columns`,
    ].join(" | "),
  },
];

function sortedRoots(rows: string): string {
  const sections = rows.split(/ \| (?=1 )/).map((section) => {
    const [head = "", ...trees] = section.split(/ \| (?=2 )/);

    return [head, ...trees.sort()].join(" | ");
  });

  return sections.join(" | ");
}

function moved(way: "mouse" | "keys", shown: string[]): (page: Page) => Promise<string[]> {
  return async (page) => {
    const faults = await buildTree(page);

    await newThread(page);
    await answered(page, LOGIN);
    await openThread(page, PLAN);

    for (const { what, rows, ...ways } of MOVES) {
      await ways[way](page);
      await turn(page);

      const found = sortedRoots(await rowsIn(page));

      faults.push(...differs(what, found, sortedRoots(rows)));
    }

    shown.push(await rowsIn(page));

    return faults;
  };
}

function byWay(way: "mouse" | "keys"): (browser: Browser) => Promise<string[]> {
  return (browser) => {
    const shown: string[] = [];

    return overRestart(browser, {
      before: moved(way, shown),
      after: (page) => untilRows(page, shown[0] ?? ""),
    });
  };
}

async function ringOf(page: Page, title: string): Promise<boolean> {
  const row = rowNamed(page, title);

  return (await row.evaluate((shown) => getComputedStyle(shown).boxShadow)) !== "none";
}

async function overNewcomer(page: Page): Promise<void> {
  await rowNamed(page, NEWCOMER).waitFor();
  await turn(page);

  const target = await rowNamed(page, NEWCOMER).boundingBox();
  const { x = 0, y = 0, width = 0, height = 0 } = target ?? {};

  await page.mouse.move(x + width / 3, y + height / 2, { steps: 3 });
  await turn(page);
}

async function whileItChanges(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nunknown`);
  await untilResting(page);
  await newThread(page);
  await answered(page, LOGIN);
  await openThread(page, PLAN);
  await say(page, "start-later real");
  await dragOver(page, rowNamed(page, LOGIN), rowNamed(page, PLAN));

  const isFirst = await ringOf(page, PLAN);

  await overNewcomer(page);

  const isNext = await ringOf(page, NEWCOMER);

  await page.getByRole("button", { name: "Settled, 1 thread" }).waitFor();
  await turn(page);
  await page.mouse.up();
  await turn(page);

  const chips = await page.getByTestId("dragged").count();
  const rows = await rowsIn(page);

  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
  await page.getByRole("button", { name: "Settled, 1 thread" }).click();

  const settled = await untilRows(page, `1 ${LOGIN}`, "the settled");

  return [
    ...differs("a ring on the first target", isFirst, true),
    ...differs("a ring on the thread that came", isNext, true),
    ...differs("the rows", rows, `1 harness-demo | 2 ${PLAN} | 3 ${NEWCOMER}`),
    ...differs("what is dragged after the drop", chips, 0),
    ...settled,
  ];
}

async function onNewcomer(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nunknown`);
  await untilResting(page);
  await newThread(page);
  await answered(page, "Two");
  await newThread(page);
  await answered(page, LOGIN);
  await openThread(page, PLAN);
  await say(page, "start-later real");
  await dragOver(page, rowNamed(page, LOGIN), rowNamed(page, PLAN));
  await rowNamed(page, NEWCOMER).waitFor();
  await turn(page);

  const { x = 0, y = 0, height = 0 } = (await rowNamed(page, NEWCOMER).boundingBox()) ?? {};

  await page.mouse.move(x + 60, y + height / 2, { steps: 3 });
  await turn(page);
  await page.mouse.up();

  return untilRows(page, `1 harness-demo | 2 ${PLAN} | 3 ${NEWCOMER} | 4 ${LOGIN}`);
}

function alone(play: (page: Page) => Promise<string[]>): (browser: Browser) => Promise<string[]> {
  return (browser) => inRoom((room) => withPage(browser, { room }, play));
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return tellAll(browser, [
    { name: "by mouse", play: byWay("mouse") },
    { name: "by keys", play: byWay("keys") },
    { name: "the dragged one is settled meanwhile", play: alone(whileItChanges) },
    { name: "onto a thread that came meanwhile", play: alone(onNewcomer) },
  ]);
}
