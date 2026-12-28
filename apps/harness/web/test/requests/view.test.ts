import { afterEach, beforeEach, expect, test, vi } from "vitest";

import type { Batch, Intent, Request } from "../../src/link/types";
import { EVERY, next, type Scene, shown, whole } from "../fixtures";

const link = vi.hoisted(() => ({
  hear: (_: Batch): void => undefined,
  intend: vi.fn<(intent: Intent) => void>(),
}));

vi.mock("../../src/link/carrier", () => ({
  carrier: {
    subscribe: (heard: (batch: Batch) => void) => {
      link.hear = heard;
    },
    intend: link.intend,
  },
}));

const asks = EVERY.questions as Scene;
let view: typeof import("../../src/requests/view");

function place(thread: number) {
  return view.useView.getState().places.get(thread);
}

function sent(): Intent[] {
  return link.intend.mock.calls.splice(0).map(([intent]) => intent);
}

beforeEach(async () => {
  vi.resetModules();
  vi.useFakeTimers();
  vi.stubGlobal("document", { activeElement: null });
  link.intend.mockClear();

  const store = await import("../../src/link/store");

  view = await import("../../src/requests/view");
  store.follow();
  view.followRequests();
  link.hear(whole(1, asks));
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("a click on a single choice picks it at once and goes on after 200 ms", () => {
  view.choose(1, true);

  const choice = { kind: "offered", at: 1 };

  expect(sent()).toEqual([{ kind: "pick", thread: 1, request: 1, question: 0, choice }]);
  vi.advanceTimersByTime(view.MOVE_ON_MS - 1);
  expect(place(1)?.steps).toEqual({});
  vi.advanceTimersByTime(1);
  expect(place(1)?.steps).toEqual({ 1: 1 });
});

test("an arrow, typing and a fold each keep the question that is shown", () => {
  const stops = [() => view.choose(0, false), () => view.typeOther("w"), () => view.toggle()];

  for (const stop of stops) {
    view.choose(1, true);
    stop();
    vi.advanceTimersByTime(2 * view.MOVE_ON_MS);
    expect(place(1)?.steps).toEqual({});
  }
});

test("the same request number in two threads is two requests", () => {
  view.choose(0, true);
  link.hear(next(2, ...shown({ ...asks, thread: 2 })));
  vi.advanceTimersByTime(2 * view.MOVE_ON_MS);
  expect(place(1)?.steps).toEqual({});
  expect(place(2)?.steps).toEqual({});

  view.toggle();
  expect(place(2)?.isFolded).toBe(true);
  link.hear(next(3, ...shown(asks)));
  expect(place(1)?.isFolded).toBe(false);
  link.hear(next(4, ...shown({ ...asks, thread: 2 })));
  expect(place(2)?.isFolded).toBe(true);
});

test("the last answer sends one reply, and a missing one sends none", () => {
  view.goOn("wide");
  expect(place(1)?.steps).toEqual({ 1: 1 });
  view.goOn("");
  view.goBack();
  expect(place(1)?.steps).toEqual({ 1: 0 });
  expect(sent()).toEqual([]);

  const request = asks.standing?.requests?.[0] as Request;
  const { ask } = request;
  const questions = ask.kind === "questions" ? ask.questions : [];
  const picked = questions.map((question) => ({ ...question, picked: [0] }));
  const answered = { kind: "questions", questions: picked, isReady: true } as const;
  const ready: Request = { ...request, ask: answered };

  link.hear(next(2, ...shown({ ...asks, standing: { requests: [ready] } })));
  view.goOn("");
  view.goOn("");
  expect(sent()).toEqual([{ kind: "reply", thread: 1, request: 1 }]);
});
