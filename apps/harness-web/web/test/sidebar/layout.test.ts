import { expect, test } from "vitest";

import type { ListItem } from "../../src/link/types";
import { drawnIn, EMPTY, HEAD, layoutOf, SETTLED, THREAD } from "../../src/sidebar/tree/layout";

const thread = (level = 0, isSettled = false) => ({ kind: "thread", level, placed: { isSettled } });
const group = (count: number, isCollapsed = false) => ({ kind: "group", count, isCollapsed });

function laidOut(rows: [string, object][]) {
  const items = new Map(rows) as unknown as ReadonlyMap<string, ListItem>;

  return layoutOf([...items.keys()], items);
}

const LIST = laidOut([
  ["g:1", group(0)],
  ["g:2", group(3)],
  ["t:1", thread()],
  ["t:2", thread(1)],
  ["t:3", thread()],
  ["g:3", group(0, true)],
]);

test("rows stand below each other, with the note of an empty group and a gap above heads", () => {
  const second = HEAD + EMPTY + 8;
  const first = second + HEAD;

  expect(LIST.tops).toEqual([
    0,
    second,
    first,
    first + THREAD,
    first + 2 * THREAD,
    first + 3 * THREAD + 8,
  ]);

  expect(LIST.height).toBe(first + 3 * THREAD + 8 + HEAD);
  expect(laidOut([["t:1", thread(0, true)]]).height).toBe(SETTLED);
});

test("a row knows its place among those of its level, also when the others are not drawn", () => {
  expect(LIST.among.map(({ at, of }) => [at, of.count])).toEqual([
    [1, 3],
    [2, 3],
    [1, 2],
    [1, 1],
    [2, 2],
    [3, 3],
  ]);
});

test("only the rows in view are drawn, and those that must stay", () => {
  const rows = Array.from({ length: 1_000 }, (_, at): [string, object] => [`t:${at}`, thread()]);
  const laid = laidOut(rows);

  expect(drawnIn(laid, [360, 432], [null, null])).toEqual([10, 11]);
  expect(drawnIn(laid, [360, 432], ["t:2", "t:900"])).toEqual([2, 10, 11, 900]);
});
