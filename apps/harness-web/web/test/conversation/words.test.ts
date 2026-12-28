import { expect, test } from "vitest";

import { spaceAbove } from "../../src/conversation/spacing";
import { nameOf, type ToolRow, wordOf } from "../../src/conversation/tools/words";
import type { Outcome } from "../../src/link/types";
import { said, tool } from "../scenes";

function row(outcome: Outcome, more: Partial<ToolRow> = {}): ToolRow {
  return tool("ls", outcome, more) as ToolRow;
}

test.each<[Outcome, string | undefined]>([
  ["running", undefined],
  ["done", undefined],
  ["failed", "Failed"],
  ["declined", "Declined"],
  ["rejected", "Rejected"],
  ["withdrawn", "Withdrawn"],
  ["cancelled", "Cancelled"],
])("the word of %s", (outcome, word) => {
  expect(wordOf(row(outcome), true)).toBe(word);
});

test("a call that runs while no turn does is not finished", () => {
  expect(wordOf(row("running"), false)).toBe("Not finished");
});

test("a call that asks says what it needs, whatever its outcome", () => {
  expect(wordOf(row("running", { asks: "permission" }), true)).toBe("Needs permission");
  expect(wordOf(row("running", { asks: "question" }), false)).toBe("Needs an answer");
});

test("the name of a row holds its title, path and state", () => {
  expect(nameOf(row("done"), false)).toBe("ls, done");
  expect(nameOf(row("running"), true)).toBe("ls, running");
  expect(nameOf(row("failed", { path: "a.rs" }), true)).toBe("ls, a.rs, failed");
  expect(nameOf(row("running", { asks: "permission" }), true)).toBe("ls, needs permission");
});

test("a message of the user stands apart, other entries stand close", () => {
  const user = said("a", "user");

  expect(spaceAbove(undefined, user)).toBe(24);
  expect(spaceAbove(user, row("done"))).toBe(44);
  expect(spaceAbove(said("a"), user)).toBe(46);
  expect(spaceAbove(row("done"), row("done"))).toBe(8);
  expect(spaceAbove(said("a"), said("b", "thought"))).toBe(12);
});
