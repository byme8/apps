import { beforeEach, expect, test, vi } from "vitest";

import { saidBy } from "../../src/board/foot/said";
import { followShift } from "../../src/board/newTask/shift";
import type { Leading } from "../../src/link/types";

type Key = Partial<KeyboardEvent>;

const heard = new Map<string, (event: Key) => void>();
const opened = vi.fn();
let now = 0;

vi.stubGlobal("window", {
  addEventListener: (kind: string, run: (event: Key) => void) => heard.set(kind, run),
});

function key(kind: "keydown" | "keyup", change: Key = {}): void {
  heard.get(kind)?.({ key: "Shift", repeat: false, timeStamp: now, ...change });
}

function tap(held = 50): void {
  key("keydown", { shiftKey: true });
  now += held;
  key("keyup");
  now += 100;
}

beforeEach(() => {
  now = 1000;
  opened.mockClear();
  followShift(opened);
});

test("Shift twice opens, once does not, and a third press starts anew", () => {
  tap();
  expect(opened).not.toHaveBeenCalled();
  tap();
  expect(opened).toHaveBeenCalledTimes(1);
  tap();
  expect(opened).toHaveBeenCalledTimes(1);
});

test("two slow presses or one that is held do not open", () => {
  tap();
  now += 400;
  tap();
  now += 1000;
  tap(450);
  tap();
  expect(opened).not.toHaveBeenCalled();
});

test("a letter, Tab, a mouse button or a lost focus between do not open", () => {
  for (const between of ["a", "Tab"]) {
    tap();
    key("keydown", { shiftKey: true });
    key("keydown", { key: between, shiftKey: true });
    key("keyup", { key: between, shiftKey: true });
    key("keyup");
  }

  for (const kind of ["pointerdown", "blur"]) {
    tap();
    heard.get(kind)?.({});
    tap();
    now += 1000;
  }

  expect(opened).not.toHaveBeenCalled();
});

test("Shift with another modifier, held down or in an input method does not open", () => {
  for (const change of [{ metaKey: true }, { repeat: true }, { isComposing: true }]) {
    tap();
    key("keydown", change);
    key("keyup");
    now += 1000;
  }

  expect(opened).not.toHaveBeenCalled();
});

const LEADING: Leading = {
  column: "needsYou",
  label: "reply",
  line: "Given to Exporter",
  written: "Export fails",
  needsUser: false,
  isBack: false,
  waiting: 0,
};

test("the bottom row says what the main agent said, does or needs", () => {
  expect(saidBy(LEADING)).toEqual({ state: null, line: "Given to Exporter", isTrouble: false });

  const working = saidBy({ ...LEADING, column: "working", label: null, line: "" });

  expect(working).toEqual({ state: "Working", line: "Export fails", isTrouble: false });

  const asks = saidBy({ ...LEADING, label: "question", line: "Which?", needsUser: true });

  expect(asks).toEqual({ state: "Question", line: "Which?", isTrouble: false });
});

test("the bottom row says that a message came back, with the reason", () => {
  const back = saidBy({ ...LEADING, label: "failed", line: "No sign-in", isBack: true });

  expect(back).toMatchObject({ state: "Not sent", isTrouble: true });
  expect(back.line).toContain("Export fails");
  expect(back.line).toContain("(No sign-in)");
});
