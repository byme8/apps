import { expect, test } from "vitest";

import { applied, hasGap, NOTHING, type Seen } from "../src/link/apply";
import { body, EVERY, LIST, next, said, SWITCH, whole } from "./fixtures";

function seen(...texts: string[]): Seen {
  return applied(NOTHING, whole(1, { rows: texts.map((text) => said(text)) }));
}

test("the next number is no gap, every other number is one", () => {
  const now = seen("first");
  const gaps = [0, 1, 2, 3].map((number) => hasGap(now, next(number)));

  expect(gaps).toEqual([true, true, false, true]);
});

test("a whole batch is taken whatever its number is", () => {
  expect(hasGap(NOTHING, whole(9, {}))).toBe(false);
  expect(hasGap(seen("first"), whole(9, {}))).toBe(false);
});

test("a picture with a wrong number is a gap, as it does not make a batch whole", () => {
  expect(hasGap(seen("first"), { ...SWITCH, number: 3 })).toBe(true);
  expect(hasGap(seen("first"), SWITCH)).toBe(false);
});

test("nothing but a whole batch is taken while one is awaited", () => {
  expect(hasGap({ ...seen("first"), isWaiting: true }, next(2))).toBe(true);
});

test.each(Object.entries(EVERY))("the scene %s is taken as it was sent", (_, scene) => {
  const { rows = [], bodies = {}, standing = {} } = scene;
  const now = applied(seen("before"), whole(5, scene));

  expect(now.order.map((key) => now.rows.get(key))).toEqual(rows);
  expect(Object.fromEntries(now.bodies)).toEqual(bodies);
  expect(now.standing).toMatchObject(standing);
  expect(now.isWaiting).toBe(false);
});

test("a grown entry is new and every other entry stays the same object", () => {
  const before = seen("first", "second");
  const [first, second] = [1, 2].map((key) => before.rows.get(key));
  const now = applied(before, next(2, { kind: "grew", key: 2, text: " and more" }));

  expect(now.rows.get(1)).toBe(first);
  expect(now.rows.get(2)).not.toBe(second);
  expect(now.rows.get(2)).toEqual(said("second and more"));
  expect(now.order).toBe(before.order);
});

test("a replaced entry leaves the other entries and the order alone", () => {
  const before = seen("first", "second");
  const second = before.rows.get(2);
  const entry = { key: 1, row: said("changed") };
  const now = applied(before, next(2, { kind: "entry", entry }));

  expect(now.rows.get(1)).toBe(entry.row);
  expect(now.rows.get(2)).toBe(second);
  expect(now.order).toBe(before.order);
});

test("an entry that left the order is forgotten with its body", () => {
  const before = applied(
    seen("first", "second"),
    next(2, { kind: "body", key: 1, body: body({}) }),
  );

  const now = applied(before, next(3, { kind: "order", keys: [2] }));

  expect(now.order).toEqual([2]);
  expect([...now.rows.keys()]).toEqual([2]);
  expect(now.bodies.size).toBe(0);
});

test("a switch empties rows, shape and bodies and leaves the list", () => {
  const before = applied(NOTHING, whole(1, EVERY["tools-edit"] ?? {}));
  const now = applied(before, SWITCH);

  expect(now.scope).toEqual({ thread: 2, subAgent: null });
  expect([...now.rows.values()]).toEqual([said("elsewhere")]);
  expect(now.shape).toEqual({ runs: [], ends: [] });
  expect(now.bodies.size).toBe(0);
  expect(now.listOrder).toEqual(LIST.map(({ key }) => key));
});
