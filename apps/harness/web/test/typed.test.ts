import { afterEach, beforeEach, expect, test, vi } from "vitest";

import type { Batch, Change, Intent } from "../src/link/types";
import { composed, next, shown, whole } from "./fixtures";
import { box } from "./fixtures/message-box";

let own = new EventTarget();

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

let number = 0;
let store: typeof import("../src/link/store");
let typed: typeof import("../src/composer/typed");

function hear(...changes: Change[]): void {
  number += 1;
  link.hear(next(number, ...changes));
}

function begin(text = ""): void {
  number = 1;
  link.hear(whole(1, { composed: text }));
}

function text(): string {
  return typed.useField.getState().text;
}

function sent(): Intent[] {
  return link.intend.mock.calls.splice(0).map(([intent]) => intent);
}

const typing = (thread: number, from: number, words: string): Intent => {
  return { kind: "typed", thread, composed: from, text: words };
};

beforeEach(async () => {
  own = new EventTarget();
  vi.stubGlobal("window", own);
  vi.useFakeTimers();
  vi.resetModules();
  link.intend.mockClear();
  store = await import("../src/link/store");
  typed = await import("../src/composer/typed");
  typed.followTyped();
  store.follow();
});

afterEach(() => {
  vi.useRealTimers();
});

test("keys between the core's text and its arrival stand after it and are sent", () => {
  begin();
  typed.type("ne");
  vi.advanceTimersByTime(typed.LONGEST_UNSENT_MS);
  typed.type("new");
  expect(sent()).toEqual([typing(1, 1, "ne")]);

  hear(composed(2, "back\nne", { number: 2, text: "back" }));
  expect(text()).toBe("back\nnew");
  expect(sent()).toEqual([typing(1, 2, "back\nnew")]);
  vi.runAllTimers();
  expect(sent()).toEqual([]);

  hear(composed(3, "back\nnew", { number: 2, text: "back" }));
  expect(text()).toBe("back\nnew");
  typed.type("back\nnewer");
  vi.runAllTimers();
  expect(sent()).toEqual([typing(1, 3, "back\nnewer")]);
});

test("several given texts keep their order and empty ones are left out", () => {
  begin("kept");
  typed.type("kept on");

  const given = ["two", "", "one"].map((one, at) => ({ number: 4 - at, text: one }));

  hear(composed(4, "", { number: 1, text: "kept" }, ...given));
  expect(text()).toBe("two\none\nkept on");
});

test("text is sent a moment after the first key, not after the last", () => {
  begin();
  typed.type("a");
  vi.advanceTimersByTime(200);
  typed.type("ab");
  vi.advanceTimersByTime(100);
  expect(sent()).toEqual([typing(1, 1, "ab")]);
});

test("text that waits goes to the thread it was typed in", () => {
  begin();
  typed.type("for one");
  hear(...shown({ thread: 2, composed: "of two" }));

  expect(sent()).toEqual([typing(1, 1, "for one")]);
  expect(text()).toBe("of two");
});

test("keys before the first picture stand after the kept text", () => {
  typed.type("early");
  typed.sendMessage();
  vi.runAllTimers();
  expect(sent()).toEqual([]);

  number = 1;

  const kept = [...shown({}).filter(({ kind }) => kind !== "composed"), composed(3, "kept")];

  link.hear({ number, whole: true, changes: kept });
  expect(text()).toBe("kept\nearly");
  expect(sent()).toEqual([typing(1, 3, "kept\nearly")]);
});

test("a whole picture of the same thread leaves the field alone", () => {
  begin("kept");
  typed.type("kept and more");
  link.hear(whole(5, { composed: "kept" }));

  expect(text()).toBe("kept and more");
});

const LEAVING: Intent[] = [
  { kind: "stop", thread: 1 },
  { kind: "open", thread: 2 },
  { kind: "new", folder: null },
  { kind: "addFolder" },
  { kind: "walk", to: "next" },
  { kind: "rename", thread: 1 },
  { kind: "remove", thread: 1 },
  { kind: "decide", dialog: 1, choice: "confirm" },
  { kind: "quit" },
];

test.each(LEAVING)("the text goes before $kind", (intent) => {
  begin();
  typed.type("text");
  store.intend(intent);
  expect(sent()).toEqual([typing(1, 1, "text"), intent]);
});

test.each(["focusout", "blur", "pagehide"])("the text goes at once on %s", (event) => {
  begin();
  typed.type("text");
  own.dispatchEvent(new Event(event));
  expect(sent()).toEqual([typing(1, 1, "text")]);
});

test("a message carries the whole text and drops what waits", () => {
  begin();
  typed.type("text");
  typed.sendMessage();
  vi.runAllTimers();

  expect(sent()).toEqual([{ kind: "send", thread: 1, composed: 1, text: "text" }]);
  expect(text()).toBe("");
});

test("a flush takes the text that waits, and only once", () => {
  begin();
  typed.type("text");
  hear({ kind: "flush", number: 1 });
  hear({ kind: "flush", number: 2 });
  vi.runAllTimers();

  expect(sent()).toEqual([
    { kind: "flushed", number: 1, typed: { thread: 1, composed: 1, text: "text" } },
    { kind: "flushed", number: 2, typed: null },
  ]);
});

function firstData(composedText: string, canSend: boolean): void {
  const first = whole(1, { composed: composedText });

  number = 1;
  link.hear({ ...first, changes: [...first.changes, box({ canSend })] });
}

test("Enter before the first data sends the text once it is there", () => {
  typed.type("early");
  typed.askToSend();
  firstData("", true);
  expect(sent().at(-1)).toEqual({ kind: "send", thread: 1, composed: 1, text: "early" });
  expect(text()).toBe("");
});

test.each([
  ["another text is there already", "", "kept", true],
  ["nothing can be sent yet", "", "", false],
  ["more was typed after it", " more", "", true],
])("Enter before the first data leaves the text in the box when %s", (...given) => {
  const [, more, kept, canSend] = given;

  typed.type("early");
  typed.askToSend();

  if (more !== "") {
    typed.type(`early${more}`);
  }

  firstData(kept, canSend);
  expect(sent().some(({ kind }) => kind === "send")).toBe(false);
  expect(text()).toBe(kept === "" ? `early${more}` : `${kept}\nearly`);
});
