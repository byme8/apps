import { expect, test } from "vitest";

import type { Question, Request } from "../../src/link/types";
import { canGoOn, firstToAnswer, next, walked } from "../../src/requests/shown";
import { headOf } from "../../src/requests/words";
import { EVERY, permission } from "../scenes";

const question = requestOf("questions");
const first = permission(1, 1, "Allow this change?");
const second = permission(2, 2, "Allow this change?");
const third = permission(3, 3, "Allow this change?");
const asking = (id: number) => ({ ...question, id });

function requestOf(name: string): Request {
  const request = EVERY[name]?.standing?.requests?.[0];

  if (!request) {
    throw new Error(`the scene ${name} asks nothing`);
  }

  return request;
}

const one: Question = {
  header: "Layout",
  text: "Which one?",
  isMultiple: false,
  options: [],
  picked: [],
  isOther: false,
  typed: "",
};

test("a new request does not replace the one that is shown", () => {
  const place = next([second], undefined, false);

  expect(place).toMatchObject({ shown: 2, index: 0, isFolded: false });
  expect(next([second, third], place, true)).toBe(place);
  expect(next([first, second], place, false)).toMatchObject({ shown: 2, index: 1 });
});

test("when the shown one closes, the one in its place comes, else the last", () => {
  const all = [first, second, third];
  const middle = walked(all, next(all, undefined, false)!, 1);

  expect(middle.shown).toBe(2);
  expect(next([first, third], middle, false)?.shown).toBe(3);
  expect(next([first], middle, false)?.shown).toBe(1);
  expect(next([], middle, false)).toBeUndefined();
  expect(walked([second], next([second], undefined, false)!, 1).shown).toBe(2);
});

test("only a question waits folded while a message is typed", () => {
  expect(next([asking(4)], undefined, true)?.isFolded).toBe(true);
  expect(next([asking(4)], undefined, false)?.isFolded).toBe(false);
  expect(next([first], undefined, true)?.isFolded).toBe(false);
});

test("the status line leads to a permission before a question", () => {
  expect(firstToAnswer([asking(1), second])).toBe(1);
  expect(firstToAnswer([asking(1), asking(2)])).toBe(0);
});

test("a question goes on with a pick or with own words, not with a blank answer", () => {
  expect(canGoOn([one], 0, "")).toBe(false);
  expect(canGoOn([one], 0, "wide")).toBe(true);
  expect(canGoOn([{ ...one, picked: [1] }], 0, "")).toBe(true);
  expect(canGoOn([{ ...one, isOther: true, typed: " " }], 0, " ")).toBe(false);
  expect(canGoOn([{ ...one, picked: [0], typed: "old words" }], 0, "old words")).toBe(true);
  expect(canGoOn([{ ...one, isMultiple: true, picked: [0] }], 0, " ")).toBe(true);
});

test("the last question waits for the answers of all", () => {
  const picked = { ...one, picked: [0] };

  expect(canGoOn([one, one], 0, "a")).toBe(true);
  expect(canGoOn([one, picked], 1, "")).toBe(false);
  expect(canGoOn([picked, one], 1, "b")).toBe(true);
});

test("the head says the words of today", () => {
  const command = permission(1, 1, "Allow running this command?");
  const edit = { ...first, title: "Edit src/list/scroll.rs" };
  const ask = { kind: "questions", questions: [one, { ...one, header: " " }], isReady: false };
  const asked = { ...command, ask: ask as never };

  expect(headOf(command, 0, "cargo test\n--all").label).toBe(
    "Permission: Allow running this command? cargo test --all",
  );

  expect(headOf(edit, 0, null).label).toBe(`Permission: Allow this change? ${edit.title}`);
  expect(headOf(asked, 0, null)).toMatchObject({ label: "Layout: Which one?", of: "1/2" });
  expect(headOf(asked, 1, null)).toMatchObject({ label: "Question: Which one?", of: "2/2" });
});
