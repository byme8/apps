import { beforeEach, expect, test, vi } from "vitest";

import type { Batch, Intent } from "../src/link/types";
import { AFTER_A_DROPPED_ONE, next, said, whole } from "./fixtures";

const link = vi.hoisted(() => ({
  hear: (_: Batch): void => undefined,
  intend: vi.fn<(intent: Intent) => void>(),
}));

vi.mock("../src/link/carrier", () => ({
  carrier: {
    subscribe: (heard: (batch: Batch) => void) => {
      link.hear = heard;
    },
    intend: link.intend,
  },
}));

const store = await import("../src/link/store");
const grown = (number: number): Batch => next(number, { kind: "grew", key: 1, text: "!" });

function shown(): unknown {
  const row = store.useSeen.getState().rows.get(1);

  return row?.kind === "text" ? row.text : row;
}

beforeEach(() => {
  store.follow();
  link.hear(whole(1, { rows: [said("hello")] }));
  link.intend.mockClear();
});

test("a gap in the numbers asks once for the whole picture and changes nothing", () => {
  link.hear(AFTER_A_DROPPED_ONE);
  link.hear(grown(4));

  expect(link.intend.mock.calls).toEqual([[{ kind: "again" }]]);
  expect(shown()).toBe("hello");
});

test("the numbers go on after the whole picture", () => {
  link.hear(grown(3));
  link.hear(whole(5, { rows: [said("hello there")] }));
  link.hear(grown(6));

  expect(link.intend).toHaveBeenCalledTimes(1);
  expect(shown()).toBe("hello there!");
});

test("an intent names the thread that is open when it is made", () => {
  store.intendHere((thread) => ({ kind: "stop", thread }));

  expect(link.intend.mock.calls).toEqual([[{ kind: "stop", thread: 1 }]]);
});

test("what runs before an intent can send its own first", () => {
  const leave = store.beforeIntent(({ kind }) => {
    if (kind === "quit") {
      store.intend({ kind: "hideNote" });
    }
  });

  store.intend({ kind: "quit" });
  leave();
  store.intend({ kind: "quit" });

  const kinds = link.intend.mock.calls.map(([{ kind }]) => kind);

  expect(kinds).toEqual(["hideNote", "quit", "quit"]);
});

test("a flush is answered with its number and the text that was not sent", () => {
  const typed = { thread: 1, composed: 1, text: "unsent" };

  store.answerFlush(() => typed);
  link.hear(next(2, { kind: "flush", number: 7 }));

  expect(link.intend.mock.calls).toEqual([[{ kind: "flushed", number: 7, typed }]]);
});
