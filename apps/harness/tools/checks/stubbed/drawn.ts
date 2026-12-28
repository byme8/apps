import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  differs,
  goTo,
  onRow,
  type Played,
  playStubbed,
  rowNamed,
  stateOf,
  turn,
} from "../support/together/acting";
import type { Core } from "../support/together/core";
import type { State } from "../support/together/listed";

const THREADS = 1_000;
const MOST_DRAWN = 90;
const FAR = 20_000;
const FAR_ENOUGH = 2_500;
const LONGEST_SCROLL_MS = 15_000;
const LAST = `Row ${String(THREADS)}`;

function many(): State {
  const threads = Array.from({ length: THREADS }, (_, at) => {
    return { id: at + 1, title: `Row ${at + 1}`, group: null, parent: null };
  });

  return stateOf(threads, { groups: [{ id: 1, name: "Empty", notes: "" }] });
}

function scrollTo(page: Page, top: number): Promise<void> {
  return page.getByRole("tree").evaluate((tree, to) => {
    tree.scrollTop = to;
  }, top);
}

async function misplaced(page: Page): Promise<string[]> {
  return page.getByRole("tree").evaluate((tree) => {
    const rows = [...tree.querySelectorAll<HTMLElement>("[data-row]")];
    const places = rows.map((row) => row.getBoundingClientRect());

    return rows.flatMap((row, at) => {
      const next = rows[at + 1];
      const here = places[at];
      const below = places[at + 1];
      const isThread = (one?: HTMLElement): boolean => one?.dataset.row?.startsWith("t:") ?? false;

      const isBeside =
        Number(row.dataset.row?.slice(2)) + 1 === Number(next?.dataset.row?.slice(2));

      const gap = here && below ? below.top - here.bottom : 0;
      const isWrong = isThread(row) && isThread(next) && isBeside && Math.abs(gap) > 0.5;

      return isWrong ? [`${gap} px under ${row.dataset.row}`] : [];
    });
  });
}

async function onlyInView(page: Page): Promise<string[]> {
  const faults: string[] = [];

  for (const top of [0, 7_777, FAR]) {
    await scrollTo(page, top);
    await turn(page);

    const drawn = await page.getByRole("treeitem").count();

    faults.push(...(drawn <= MOST_DRAWN ? [] : [`${drawn} rows are drawn at ${top}`]));
    faults.push(...(await misplaced(page)));

    faults.push(
      ...(await page.getByRole("tree").evaluate((tree) => {
        const { left, top: start, bottom } = tree.getBoundingClientRect();
        const middle = (start + bottom) / 2;

        const isThere = [start + 20, middle, bottom - 20].map((y) =>
          document.elementFromPoint(left + 60, y)?.closest("[data-row]"),
        );

        return isThere.every(Boolean) ? [] : ["a part of the list is empty"];
      })),
    );
  }

  return faults;
}

async function byKey(page: Page): Promise<string[]> {
  await goTo(page, "Row 3");
  await scrollTo(page, FAR);
  await turn(page);

  const faults = await onRow(page, "Row 3");

  await page.keyboard.press("ArrowDown");
  await turn(page);
  faults.push(...(await onRow(page, "Row 4")));

  const top = await page.getByRole("tree").evaluate((tree) => tree.scrollTop);

  faults.push(...(top < 300 ? [] : [`the list stands at ${top} with the focus on row 4`]));
  await page.keyboard.press("End");
  await turn(page);
  faults.push(...(await onRow(page, LAST)));

  const place = await rowNamed(page, LAST).boundingBox();
  const list = await page.getByRole("tree").boundingBox();
  const isIn = place && list && place.y + place.height <= list.y + list.height + 1;

  return [...faults, ...(isIn ? [] : ["the last row has the focus out of view"])];
}

async function untilFar(page: Page): Promise<void> {
  await page.waitForFunction(
    (far) => (document.querySelector('[role="tree"]')?.scrollTop ?? 0) > far,
    FAR_ENOUGH,
    { timeout: LONGEST_SCROLL_MS },
  );
}

async function dragsFar(page: Page, core: Core): Promise<string[]> {
  const tree = await page.getByRole("tree").boundingBox();
  const from = await rowNamed(page, "Row 2").boundingBox();

  if (!tree || !from) {
    return ["no list"];
  }

  const x = tree.x + 60;

  await page.mouse.move(x, from.y + 10);
  await page.mouse.down();
  await page.mouse.move(x + 10, from.y + 20);
  await page.mouse.move(x, tree.y + tree.height - 4, { steps: 4 });
  await untilFar(page);
  await page.mouse.move(x, tree.y + tree.height / 2, { steps: 4 });
  await turn(page);

  const under = await page.evaluate(
    ([left, y]) => document.elementFromPoint(left, y)?.closest<HTMLElement>("[data-row]")?.id,
    [x, tree.y + tree.height / 2] as const,
  );

  await page.mouse.up();
  await turn(page);

  const moved = core.state.threads.find(({ id }) => id === 2)?.parent;

  return [
    ...(Number(under?.slice(2)) > 60 ? [] : [`dropped on ${under}`]),
    ...differs("the new parent", `t:${moved}`, under),
  ];
}

const CASES: Played[] = [
  { name: "only the rows in view", state: many(), play: onlyInView },
  { name: "keys with the row out of view", state: many(), play: byKey },
  { name: "a drag far down", state: many(), play: dragsFar },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
