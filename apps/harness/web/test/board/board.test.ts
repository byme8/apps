import { expect, test, vi } from "vitest";

import type { Apparatus, BoardCard } from "../../src/link/types";

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const { besideOf, currentOf } = await import("../../src/board/current");

const { canGoTo, nameOfCard, NO_LEADER, placeOf, whyBlocked } =
  await import("../../src/board/words");

function card(thread: number, column: BoardCard["column"]): BoardCard {
  return {
    thread,
    board: null,
    column,
    label: column === "needsYou" ? "reply" : null,
    line: "Found it",
    progress: "",
    risk: null,
    title: `Thread ${thread}`,
    folder: "nobs",
    parent: null,
    forkedFrom: null,
    noFork: null,
    used: 0,
    below: [],
    canSettle: true,
    asksToSettle: false,
    canMove: column !== "working",
    canBeReady: column !== "working",
    canStart: false,
    go: null,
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

  expect(nameOfCard({ ...card(4, "done"), forkedFrom: "Exporter", parent: "Plan" })).toBe(
    "Done, Thread 4, Found it, forked from Exporter, under Plan, nobs",
  );

  expect(nameOfCard({ ...card(1, "working"), line: "" })).toBe("Working, Thread 1, nobs");
});

test("a card goes to every other place but Working, and to Ready only when it can", () => {
  const places = (from: BoardCard) => {
    return (["ready", "working", "needsYou", "parked", "done"] as const).filter((to) => {
      return canGoTo(from, to);
    });
  };

  expect(places(card(1, "ready"))).toEqual(["needsYou", "parked", "done"]);
  expect(places(card(1, "needsYou"))).toEqual(["ready", "parked", "done"]);
  expect(places({ ...card(1, "done"), canBeReady: false })).toEqual(["needsYou", "parked"]);
  expect(places({ ...card(1, "needsYou"), canMove: false })).toEqual([]);
});

test("a place is the column, with the label where the card has one", () => {
  expect(placeOf(card(1, "parked"))).toBe("Parked");
  expect(placeOf(card(1, "needsYou"))).toBe("Needs you, Reply");
});

test("the card that holds a folded thread is current for it", () => {
  const below = [{ thread: 7, title: "Below", column: "done" as const, label: null }];
  const holder = { ...card(3, "needsYou"), below };

  expect(currentOf([card(1, "working"), holder], 7)).toBe(3);
});
