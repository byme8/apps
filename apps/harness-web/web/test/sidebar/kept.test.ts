import { expect, test } from "vitest";

import { firstKept, heldRow } from "../../src/sidebar/tree/kept";

const BEFORE = ["g:1", "t:1", "t:2", "t:3", "f:/a", "t:4", "t:5", "t:6"];
const offsets = BEFORE.map((_, at) => (at - 3) * 36 - 10);

function held(after: string[], top = 3) {
  return heldRow(BEFORE, after, { top, offsets });
}

test("a row that comes above leaves the top row where it is", () => {
  expect(held(["g:1", "t:9", ...BEFORE.slice(1)])).toEqual({ key: "t:3", offset: -10 });
});

test("a row that goes above leaves the top row where it is", () => {
  expect(held(BEFORE.filter((key) => key !== "t:1"))).toEqual({ key: "t:3", offset: -10 });
});

test("a top row that moves up does not take the list along", () => {
  const after = ["g:1", "t:3", "t:1", "t:2", "f:/a", "t:4", "t:5", "t:6"];

  expect(firstKept(BEFORE, after, 3)).toEqual({ before: 5, after: 5 });
  expect(held(after)).toEqual({ key: "t:4", offset: 62 });
});

test("a top row that moves to another group does not take the list along", () => {
  const after = ["g:1", "t:1", "t:2", "f:/a", "t:3", "t:4", "t:5", "t:6"];

  expect(held(after)).toEqual({ key: "t:4", offset: 62 });
});

test("a top row that goes makes room for the next one", () => {
  const after = BEFORE.filter((key) => key !== "t:3");

  expect(held(after)).toEqual({ key: "f:/a", offset: 0 });
  expect(held(BEFORE.slice(0, 3))).toBeUndefined();
});

test("a group that is closed at the top stays at the top", () => {
  const after = ["g:1", "f:/a", "t:4", "t:5", "t:6"];

  expect(held(after, 0)).toEqual({ key: "g:1", offset: -118 });
});

test("a folder that moves up takes its threads along and the rest stays", () => {
  const after = ["f:/a", "t:4", "t:5", "t:6", "g:1", "t:1", "t:2", "t:3"];

  expect(firstKept(BEFORE, after, 5)).toEqual({ before: 5, after: 1 });
  expect(firstKept([], after, 0)).toBeUndefined();
});
