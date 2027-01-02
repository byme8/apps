import { expect, test, vi } from "vitest";

import type { BoardCard, BoardLane } from "../../src/link/types";

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const { besideOf, currentOf } = await import("../../src/board/current");
const { countsOf, rowOf, stepOf } = await import("../../src/board/lanes/rows");

function card(thread: number, board: string, column: BoardCard["column"]): BoardCard {
  return {
    thread,
    board,
    column,
    label: null,
    line: "",
    progress: "",
    risk: null,
    title: `Thread ${thread}`,
    folder: "",
    parent: null,
    forkedFrom: null,
    noFork: null,
    used: 0,
    below: [],
    canSettle: true,
    asksToSettle: false,
    canMove: true,
    canBeReady: true,
    canStart: false,
    go: null,
  };
}

function lane(board: string, isFolded = false): BoardLane {
  return { board, name: board, isFolded };
}

const CARDS = [
  card(1, "a", "ready"),
  card(2, "a", "needsYou"),
  card(3, "a", "needsYou"),
  card(4, "b", "needsYou"),
  card(5, "b", "done"),
];

const LANES = [lane("a"), lane("b", true)];
const AROUND = { row: null, card: undefined, cards: CARDS, lanes: LANES, isStack: false };

test("after a card goes its own column of its board is next, then the rest of that board", () => {
  const without = (thread: number) => CARDS.filter((each) => each.thread !== thread);

  expect(besideOf(CARDS, 2, without(2))).toBe(3);
  expect(besideOf(CARDS, 3, without(3))).toBe(2);
  expect(besideOf(CARDS, 1, without(1))).toBe(2);
  expect(besideOf([card(6, "c", "done"), ...CARDS], 6, CARDS)).toBeNull();
});

test("in a narrow window the first card of Needs you is current", () => {
  expect(currentOf(CARDS, null, true)).toBe(2);
  expect(currentOf(CARDS, null)).toBe(1);
});

test("the row of a board stays current while the board is shown", () => {
  const row = { board: "a", part: "all" } as const;

  expect(rowOf({ ...AROUND, row })).toEqual(row);
  expect(rowOf({ ...AROUND, row: { board: "gone", part: "all" } })).toBeNull();
});

test("a card of a folded board gives its place to the row of the board", () => {
  expect(rowOf({ ...AROUND, card: CARDS[3] })).toEqual({ board: "b", part: "all" });
  expect(rowOf({ ...AROUND, card: CARDS[0] })).toBeNull();
});

test("in a narrow window a row is that of a section which has cards of the board", () => {
  const around = { ...AROUND, isStack: true };

  expect(rowOf({ ...around, card: CARDS[4] })).toEqual({ board: "b", part: "done" });
  expect(rowOf({ ...around, row: { board: "a", part: "ready" } })?.part).toBe("ready");
  expect(rowOf({ ...around, row: { board: "a", part: "parked" } })?.part).toBe("needsYou");
});

test("a board counts its cards and leaves out empty columns", () => {
  expect(countsOf(CARDS.filter(({ board }) => board === "a"))).toMatch(/^.*2 need you.*$/);
  expect(countsOf(CARDS.filter(({ board }) => board === "b"))).toContain("1 needs you");
  expect(countsOf(CARDS)).not.toContain("parked");
  expect(countsOf([])).toBe("");
});

test("in a section a board moves past the next one that is shown there", () => {
  expect(stepOf("a", false, ["a", "c"])).toEqual({ kind: "at", board: "c" });
  expect(stepOf("c", true, ["a", "c"])).toEqual({ kind: "at", board: "a" });
  expect(stepOf("a", true, ["a", "c"])).toBeNull();
  expect(stepOf("a", true, undefined)).toEqual({ kind: "up" });
});
