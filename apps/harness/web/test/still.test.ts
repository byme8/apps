import { expect, test } from "vitest";

import { stayingOf, withArrived } from "../src/conversation/still";

function staying(ranks: number[], still: number[]): number[] {
  const rows = ranks.map((rank) => ({ row: rank, rank, isStill: still.includes(rank) }));

  return [...stayingOf(rows)].sort((one, other) => one - other);
}

test("without a page as few rows as possible are moved", () => {
  expect(staying([5, 2, 3, 4], [])).toEqual([2, 3, 4]);
});

test("a row with a page is never moved, however many others must be", () => {
  expect(staying([5, 2, 3, 4], [5])).toEqual([5]);
  expect(staying([1, 9, 2, 3, 6, 4, 12], [9, 12])).toEqual([1, 9, 12]);
});

test("rows in order all stay", () => {
  expect(staying([1, 2, 3], [2])).toEqual([1, 2, 3]);
  expect(staying([], [])).toEqual([]);
});

function stayingWith(ranks: number[], still: number[], arrived: number): number[] {
  const rows = ranks.map((rank) => ({ row: rank, rank, isStill: still.includes(rank) }));

  return [...stayingOf(withArrived(rows, arrived))].sort((one, other) => one - other);
}

test("a page that has just come stays, and the rows around it are moved", () => {
  expect(stayingWith([5, 2, 3, 4], [], 5)).toEqual([5]);
  expect(stayingWith([1, 9, 2, 3], [1], 9)).toEqual([1, 9]);
});

test("a page that has just come moves when an older page would have to", () => {
  expect(stayingWith([5, 2, 3, 4], [3], 5)).toEqual([2, 3, 4]);
});
