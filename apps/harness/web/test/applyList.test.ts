import { expect, test } from "vitest";

import { applied, NOTHING, type Seen } from "../src/link/apply";
import type { ListEntry } from "../src/link/types";
import { LIST, next, whole } from "./fixtures";

function listed(): Seen {
  return applied(NOTHING, whole(1, {}));
}

test("the list is taken in its order", () => {
  const now = listed();

  expect(now.isListed).toBe(true);
  expect(now.listOrder).toEqual(LIST.map(({ key }) => key));
  expect(now.listOrder.map((key) => now.listItems.get(key))).toEqual(LIST.map(({ item }) => item));
});

test("a changed row leaves the other rows and the order alone", () => {
  const before = listed();
  const other = before.listItems.get("t:2");
  const old = before.listItems.get("t:1");
  const entry = { key: "t:1", item: { ...old, mark: "failed" } } as ListEntry;
  const now = applied(before, next(2, { kind: "listItem", entry }));

  expect(now.listItems.get("t:1")).toBe(entry.item);
  expect(now.listItems.get("t:2")).toBe(other);
  expect(now.listOrder).toBe(before.listOrder);
});

test("a row that left the order is forgotten", () => {
  const now = applied(listed(), next(2, { kind: "listOrder", keys: ["t:3", "f:/list"] }));

  expect(now.listOrder).toEqual(["t:3", "f:/list"]);
  expect([...now.listItems.keys()].sort()).toEqual(["f:/list", "t:3"]);
});

test("note, dialog, width and light or dark are each kept", () => {
  const note = { text: "Not saved.", isFailure: true, canHide: false };
  const rest = { title: "Rename", text: "One", confirm: "Rename", problem: null };
  const dialog = { kind: "name", number: 1, ...rest } as const;

  const now = applied(
    listed(),
    next(
      2,
      { kind: "appearance", appearance: "dark" },
      { kind: "sidebar", width: 300 },
      { kind: "note", note },
      { kind: "dialog", dialog },
    ),
  );

  expect(now).toMatchObject({ appearance: "dark", sidebarWidth: 300, note, dialog });
});

test("what was seen before a change of the list stays as it was", () => {
  const before = applied(NOTHING, whole(1, {}));
  const keys = before.listOrder.slice(1);
  const count = before.listItems.size;
  const now = applied(before, next(2, { kind: "listOrder", keys }));

  expect(count).toBeGreaterThan(1);
  expect(before.listItems.size).toBe(count);
  expect(now.listItems.size).toBe(count - 1);
});
