import { expect, test } from "vitest";

import type { DiffPart } from "../../src/code/files";
import { textOfSide, withPatches } from "../../src/conversation/select/diffs";
import { keysBetween, keysKept } from "../../src/conversation/select/keep";
import { DIFF } from "../scenes";

const part = DIFF as DiffPart;

test("a side is copied whole, from the texts or else from the patch", () => {
  expect(textOfSide(part, "new")).toBe(part.sides?.new);
  expect(textOfSide(part, "old")).toBe(part.sides?.old);
  expect(textOfSide({ ...part, sides: null }, "old")).toBe("fn resize(&mut self) {}");

  expect(textOfSide({ ...part, sides: null }, "new")).toBe(
    "fn resize(&mut self) {\n    self.measure();\n}",
  );
});

test("the mark of a diff that is only in part inside a selection is not copied", () => {
  expect(withPatches("before\n\uE0F0a\uE0F1\n")).toBe("before\n\n");
  expect(withPatches("\uE0F2a\uE0F1after")).toBe("after");
});

test("every entry between both ends of a selection is kept", () => {
  expect(keysBetween([1, 2, 5, 7, 9], { from: 2, to: 7 })).toEqual(["2", "5", "7"]);
  expect(keysBetween([1, 2], undefined)).toEqual([]);
});

test("the reply whose note is being named is kept beside a selection", () => {
  expect(keysKept([1, 2, 5, 7], { from: 2, to: 5 }, 7)).toEqual(["2", "5", "7"]);
  expect(keysKept([1, 2, 5], { from: 2, to: 5 }, 5)).toEqual(["2", "5"]);
  expect(keysKept([1, 2], undefined, 9)).toEqual([]);
  expect(keysKept([1, 2], undefined, null)).toEqual([]);
});
