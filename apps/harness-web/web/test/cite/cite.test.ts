import { expect, test } from "vitest";

import { anchorAt, beside } from "../../src/cite/bounds";
import { citedLines, type Line, wholeLines } from "../../src/cite/lines";
import { DIFF } from "../scenes";

function line(number: number, text: string, more: Partial<Line> = {}): Line {
  return { number, text, isRemoved: false, isAfterGap: false, ...more };
}

const removed = { isRemoved: true };

test("lines of the new side carry the removed ones between them", () => {
  expect(citedLines([line(3, "old", removed), line(3, "new"), line(4, "next")])).toEqual({
    side: "new",
    first: 3,
    last: 4,
    text: "old\nnew\nnext",
  });
});

test("removed lines alone are of the old side", () => {
  expect(citedLines([line(7, "a", removed), line(8, "b", removed)])).toEqual({
    side: "old",
    first: 7,
    last: 8,
    text: "a\nb",
  });
});

test("a gap is allowed only where the diff shows one", () => {
  expect(citedLines([line(3, "a"), line(9, "b")])).toBeUndefined();
  expect(citedLines([line(3, "a"), line(9, "b", { isAfterGap: true })])?.last).toBe(9);
});

test("nothing but blanks is not cited", () => {
  expect(citedLines([])).toBeUndefined();
  expect(citedLines([line(1, "  ")])).toBeUndefined();
});

test("a whole side is cited from its first line", () => {
  if (DIFF.kind !== "diff") {
    throw new Error("the fixture is no diff");
  }

  expect(wholeLines(DIFF, "new")).toMatchObject({ side: "new", first: 1, last: 3 });
  expect(wholeLines(DIFF, "old")).toMatchObject({ side: "old", first: 1, last: 1 });
});

test("the chip stands 6 right and 10 below, and goes with the text", () => {
  const box = { left: 100, top: 200, right: 300, bottom: 240 };
  const anchor = anchorAt({ x: 250, y: 235 }, box);

  expect(beside(anchor, box)).toEqual({ x: 256, y: 245 });
  expect(beside(anchor, { ...box, top: 100, bottom: 140 })).toEqual({ x: 256, y: 145 });
  expect(beside(anchor, { ...box, right: 200 }).x).toBe(206);
});
