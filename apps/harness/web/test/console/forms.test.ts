import { expect, test } from "vitest";

import { goOf, startOf } from "../../src/console/forms/starts";
import type { Filled, Kind } from "../../src/link/types";
import { KINDS } from "../fixtures/console/kinds";

function started(kind: Kind): Filled {
  const form = KINDS.find((one) => one.kind === kind);

  if (!form) {
    throw new Error(`no form for ${kind}`);
  }

  return startOf(form);
}

test("only what changes something asks for permission from the start", () => {
  const asking = KINDS.map(startOf).filter(({ asks }) => asks);

  expect(asking.map(({ kind }) => kind)).toEqual(["edit", "create", "command"]);
});

test("a form starts with the texts of the core, one question or three steps", () => {
  expect(started("search").texts).toEqual(["measureRows", "src/list.ts:3\nsrc/measure.ts:1"]);
  expect(started("question").questions).toHaveLength(1);

  expect(started("plan").steps.map(({ progress }) => progress)).toEqual([
    "completed",
    "inProgress",
    "pending",
  ]);
});

test("the button says what happens", () => {
  const read = started("read");
  const question = started("question");

  expect(goOf(read)).toBe("Run");
  expect(goOf({ ...read, finish: "failed" })).toBe("Run");
  expect(goOf({ ...read, finish: "later" })).toBe("Start");
  expect(goOf({ ...read, finish: "later", asks: true })).toBe("Ask for permission");
  expect(goOf(question)).toBe("Ask question");

  expect(goOf({ ...question, questions: [...question.questions, ...question.questions] })).toBe(
    "Ask questions",
  );

  expect((["think", "plan", "page", "changeSource"] as const).map(started).map(goOf)).toEqual([
    "Show thought",
    "Show plan",
    "Show page",
    "Change source",
  ]);
});
