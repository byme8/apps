import { expect, test, vi } from "vitest";

import type { Apparatus, BoardCard } from "../../src/link/types";

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const { besideOf, currentOf } = await import("../../src/board/current");
const { nameOfCard, NO_LEADER, whyBlocked } = await import("../../src/board/words");

function card(thread: number, column: BoardCard["column"]): BoardCard {
  return {
    thread,
    column,
    label: column === "needsYou" ? "reply" : null,
    line: "Found it",
    title: `Thread ${thread}`,
    folder: "nobs",
    parent: null,
    canSettle: true,
    asksToSettle: false,
    hasDone: column === "needsYou",
    canDrop: column === "needsYou",
  };
}

const CARDS = [card(1, "working"), card(2, "needsYou"), card(3, "needsYou"), card(4, "done")];

function apparatus(change: Partial<Apparatus>): Apparatus {
  return { isOn: false, main: null, blocked: null, ...change };
}

test("the current card is the one that was left, else the first", () => {
  expect(currentOf(CARDS, 3)).toBe(3);
  expect(currentOf(CARDS, 9)).toBe(1);
  expect(currentOf([], 3)).toBeNull();
});

test("after a card goes the next one of its column is current, else the one before", () => {
  expect(besideOf(CARDS, 2, CARDS)).toBe(3);
  expect(besideOf(CARDS, 3, CARDS)).toBe(2);
  expect(besideOf(CARDS, 4, CARDS)).toBeNull();
  expect(besideOf(CARDS, 2, [card(4, "done")])).toBeNull();
});

test("the button says why the mode cannot go on, and never blocks switching it off", () => {
  expect(whyBlocked(apparatus({}), true)).toBeNull();
  expect(whyBlocked(apparatus({ blocked: "noAgent" }), true)).toBe(NO_LEADER);
  expect(whyBlocked(apparatus({ blocked: "starting" }), true)).not.toBeNull();
  expect(whyBlocked(apparatus({}), false)).not.toBeNull();
  expect(whyBlocked(apparatus({ isOn: true, blocked: "noAgent" }), false)).toBeNull();
});

test("a card is announced with label or column, title, line, parent and folder", () => {
  expect(nameOfCard({ ...card(2, "needsYou"), parent: "Plan" })).toBe(
    "Reply, Thread 2, Found it, under Plan, nobs",
  );

  expect(nameOfCard({ ...card(1, "working"), line: "" })).toBe("Working, Thread 1, nobs");
});
