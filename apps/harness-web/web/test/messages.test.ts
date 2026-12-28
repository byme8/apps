import { afterEach, expect, test, vi } from "vitest";

import type { Said } from "../src/page/messages";

const own = new EventTarget();

vi.stubGlobal("window", own);

const { hearPage, HIGHEST, LOWEST, understood } = await import("../src/page/messages");

const page = {} as Window;
const heard = vi.fn<(said: Said) => void>();

function post(source: object | null, harness: unknown): void {
  own.dispatchEvent(Object.assign(new Event("message"), { source, data: { harness } }));
}

afterEach(() => {
  heard.mockClear();
});

test("a message is heard only from the window of a page that is shown", () => {
  const leave = hearPage(page, heard);
  const height = { kind: "height", height: 300 };

  post({}, height);
  post(null, height);
  expect(heard).not.toHaveBeenCalled();

  post(page, height);
  expect(heard.mock.calls).toEqual([[height]]);

  leave();
  post(page, height);
  expect(heard).toHaveBeenCalledTimes(1);
});

const MALFORMED: unknown[] = [
  undefined,
  null,
  "height",
  {},
  { harness: null },
  { harness: { kind: "height" } },
  { harness: { kind: "height", height: "300" } },
  { harness: { kind: "height", height: Number.NaN } },
  { harness: { kind: "height", height: Number.POSITIVE_INFINITY } },
  { harness: { kind: "blocked", hosts: "example.com" } },
  { harness: { kind: "openLink", url: "https://example.com" } },
  { harness: { kind: "offer" } },
  { harness: { kind: "offer", text: ["a"] } },
  { harness: { kind: "link", url: 7 } },
  { harness: { kind: "link", url: `https://a.b/${"x".repeat(9_000)}` } },
  { harness: { kind: "key", key: "Tab" } },
  { harness: { kind: "key", key: "x".repeat(50), code: "Tab" } },
  { harness: { kind: "scrolled", x: 0, y: Number.NaN } },
];

test.each(MALFORMED)("%j is not understood", (data) => {
  expect(understood(data)).toBeUndefined();
});

test("a height is held to the limits", () => {
  const heights = [-5, 300.4, 1e9].map((height) =>
    understood({ harness: { kind: "height", height } }),
  );

  expect(heights).toEqual([LOWEST, 300, HIGHEST].map((height) => ({ kind: "height", height })));
});

test("only names of hosts are kept, and at most five of them", () => {
  const forged = ["example.com", 7, "a b", "<b>x</b>", "x".repeat(81), "localhost:3000"];
  const many = ["a.b", "c.d", "e.f", "g.h", "i.j"];
  const hosts = [...forged, ...many];

  expect(understood({ harness: { kind: "blocked", hosts } })).toEqual({
    kind: "blocked",
    hosts: ["example.com", "localhost:3000", "a.b", "c.d", "e.f"],
  });
});

test("a modifier counts only when it is really true", () => {
  const key = { kind: "key", key: "b", code: "KeyB", meta: true, shift: 1, ctrl: "yes" };

  expect(understood({ harness: key })).toEqual({
    ...{ kind: "key", key: "b", code: "KeyB" },
    ...{ meta: true, shift: false, ctrl: false, alt: false },
  });
});
