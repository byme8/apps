import { afterEach, beforeEach, expect, test, vi } from "vitest";

import type { Intent, NotesDialog } from "../../src/link/types";

const told: Intent[] = [];

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: (intent: Intent) => told.push(intent) },
}));

vi.stubGlobal("window", { addEventListener: () => undefined });

const { intend } = await import("../../src/link/store");
const { countOf } = await import("../../src/notes/Count");
const notes = await import("../../src/notes/typing");

const { followNotes, hearNotes, lengthOf, saveNotes, takeStep, typeNotes, useNotes } = notes;

const SHOWN: NotesDialog = {
  number: 7,
  group: 1,
  name: "Release",
  text: "On Friday.",
  put: 1,
  theirs: null,
  isGone: false,
  isLeaving: false,
  canSave: false,
};

let stop = (): void => undefined;

beforeEach(() => {
  vi.useFakeTimers();
  told.length = 0;
  stop = followNotes();
  hearNotes(SHOWN);
});

afterEach(() => stop());

function steps() {
  return told.map((intent) => (intent.kind === "notes" ? intent.step : intent.kind));
}

test("the text goes 300 ms after the first letter that was not sent", () => {
  typeNotes("On Friday. A", false);
  vi.advanceTimersByTime(200);
  typeNotes("On Friday. At", false);
  vi.advanceTimersByTime(99);
  expect(steps()).toEqual([]);

  vi.advanceTimersByTime(1);
  expect(steps()).toEqual([{ kind: "typed", put: 1, text: "On Friday. At" }]);
});

test("letters go before a step, a quit and a flush", () => {
  typeNotes("a", false);
  takeStep("leave");
  typeNotes("ab", false);
  intend({ kind: "quit" });
  typeNotes("abc", false);
  intend({ kind: "flushed", number: 1, typed: null });

  expect(steps()).toEqual([
    { kind: "typed", put: 1, text: "a" },
    { kind: "leave" },
    { kind: "typed", put: 1, text: "ab" },
    "quit",
    { kind: "typed", put: 1, text: "abc" },
    "flushed",
  ]);
});

test("Save carries the letters itself", () => {
  typeNotes("a", false);
  saveNotes();
  vi.advanceTimersByTime(1000);
  expect(steps()).toEqual([{ kind: "save", put: 1, text: "a" }]);
});

test("new notes replace a field in which nothing was typed", () => {
  hearNotes({ ...SHOWN, text: "On Monday.", put: 2 });
  expect(useNotes.getState()).toMatchObject({ text: "On Monday.", put: 2 });
});

test("new notes never replace letters that were not sent, they go with the old number", () => {
  typeNotes("On Friday. Early", false);
  hearNotes({ ...SHOWN, text: "On Monday.", put: 2 });

  expect(steps()).toEqual([{ kind: "typed", put: 1, text: "On Friday. Early" }]);
  expect(useNotes.getState()).toMatchObject({ text: "On Friday. Early", put: 2 });
});

test("new notes never replace letters that are on their way", () => {
  typeNotes("On Friday. Early", false);
  vi.advanceTimersByTime(300);
  hearNotes({ ...SHOWN, text: "On Monday.", put: 2 });
  expect(useNotes.getState().text).toBe("On Friday. Early");

  hearNotes({ ...SHOWN, text: "On Friday. Early", put: 3 });
  hearNotes({ ...SHOWN, text: "On Monday.", put: 4 });
  expect(useNotes.getState()).toMatchObject({ text: "On Monday.", put: 4 });
});

test("their notes are taken when the user asks for them", () => {
  typeNotes("On Friday. Early", false);
  takeStep("useTheirs");
  hearNotes({ ...SHOWN, text: "On Monday.", put: 2 });
  expect(useNotes.getState().text).toBe("On Monday.");
});

test("text that was typed and taken back is not waited for", () => {
  typeNotes("On Friday.", false);
  vi.advanceTimersByTime(300);
  hearNotes({ ...SHOWN, text: "On Monday.", put: 2 });
  expect(useNotes.getState().text).toBe("On Monday.");
});

test("the count is told from 15,000 characters on and says when it is too long", () => {
  expect(countOf(14_999)).toBeNull();
  expect(countOf(15_204)).toBe("15,204 of 16,000 characters");
  expect(countOf(16_204)).toBe("16,204 of 16,000 characters. Shorten the text to save it.");
  expect(lengthOf("  \n ")).toBe(0);
  expect(lengthOf("a\u{1F600}b")).toBe(3);
});
