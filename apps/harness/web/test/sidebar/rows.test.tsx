import { renderToString } from "react-dom/server";
import { expect, test, vi } from "vitest";

import type { Mark, ThreadItem } from "../../src/link/types";
import { PLACED } from "../fixtures";

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

const { ageOf } = await import("../../src/sidebar/age");
const { found, labelOf, toggled } = await import("../../src/sidebar/folders");
const { nameOf, ThreadRow } = await import("../../src/sidebar/ThreadRow");
const { nameOfSettled } = await import("../../src/sidebar/settled/SettledRow");
const { settledName } = await import("../../src/sidebar/settled/SettledButton");
const { SectionRow } = await import("../../src/sidebar/SectionRow");

const MINUTE = 60_000;
const NOW = 1_766_800_000_000;

const THREAD: ThreadItem = {
  id: 1,
  title: "Fix the login page",
  folder: null,
  agent: "Fake agent",
  used: NOW,
  isDraft: false,
  mark: "none",
  unavailable: null,
  hasSession: true,
  hasUnsent: false,
  asksBeforeRemoval: false,
  level: 0,
  placed: PLACED,
  groupName: null,
};

const FOLDERS = ["/work/shop", "/work/demo", "/other/empty"].map((path, at) => ({
  path,
  name: path.split("/").at(-1) ?? "",
  isChosen: at === 1,
  isRemovable: false,
  symbolsFrom: null,
}));

function rowOf(more: Partial<ThreadItem>): string {
  return renderToString(
    <ThreadRow
      at={1}
      count={1}
      isCurrent
      isFound={false}
      isOpen={false}
      item={{ ...THREAD, ...more }}
    />,
  );
}

function sectionOf(more: { isCollapsed: boolean; count?: number }): string {
  const item = { kind: "section", name: "shop", tooltip: "/work/shop", folder: "/work/shop" };
  const all = { ...item, count: 2, mark: "waiting", ...more } as const;

  return renderToString(
    <SectionRow at={1} count={1} id="f:/work/shop" isCurrent={false} item={all as never} />,
  );
}

test("an age is told in one unit, and not at all when it is not known", () => {
  const ages = [0, 1, 59, 60, 23 * 60, 24 * 60, 40 * 24 * 60];

  expect(ages.map((past) => ageOf(NOW - past * MINUTE, NOW))).toEqual([
    "now",
    "1m",
    "59m",
    "1h",
    "23h",
    "1d",
    "40d",
  ]);

  expect(ageOf(0, NOW)).toBe("");
  expect(ageOf(NOW + MINUTE, NOW)).toBe("now");
});

test("the name of a row says the agent and the state", () => {
  expect(nameOf(THREAD)).toBe("Fix the login page, Fake agent");

  expect(nameOf({ ...THREAD, isDraft: true, folder: "shop" })).toBe(
    "Fix the login page, Fake agent, shop, Draft",
  );

  expect(nameOf({ ...THREAD, mark: "waiting" })).toBe("Fix the login page, Fake agent, Permission");
});

test("a mark stands with its word where the age stands", () => {
  const words: [Mark, string][] = [
    ["finished", "Finished"],
    ["working", "Working"],
    ["held", "Message"],
    ["failed", "Failed"],
    ["asking", "Question"],
    ["waiting", "Permission"],
  ];

  for (const [mark, word] of words) {
    expect(rowOf({ mark })).toContain(`${word}</span>`);
  }
});

test("only a draft can be discarded in its row", () => {
  expect(rowOf({})).not.toContain("Discard draft");
  expect(rowOf({ isDraft: true })).toContain('aria-label="Discard draft Fix the login page"');
});

test("a thread at rest can be settled, one at work says why not", () => {
  const settle = 'aria-label="Settle Fix the login page"';
  const why = "Can be settled when its agent has finished.";

  expect(rowOf({ placed: { ...PLACED, canSettle: true } })).toContain(settle);
  expect(rowOf({ placed: { ...PLACED, canSettle: true } })).not.toContain(why);
  expect(rowOf({ mark: "working" })).toContain(why);
  expect(rowOf({ isDraft: true })).not.toContain(settle);
});

test("a tree says its level, whether it is open and what it hides", () => {
  const folded = rowOf({ level: 2, placed: { ...PLACED, below: 3, isFolded: true } });

  expect(folded).toContain('aria-label="Fix the login page, Fake agent, folded, 3 below"');
  expect(folded).toContain('aria-expanded="false"');
  expect(folded).toContain('aria-level="4"');
  expect(folded).toContain('aria-label="Unfold Fix the login page"');
  expect(folded).toContain("padding-inline-start:60px");
  expect(rowOf({ level: 9 })).toContain("padding-inline-start:84px");
  expect(rowOf({})).not.toContain("aria-expanded");
});

test("a settled thread names its folder and its group", () => {
  const item = { ...THREAD, folder: "shop", groupName: "Release" };

  expect(nameOfSettled(item)).toBe("Fix the login page, Fake agent, shop, Release");

  expect([0, 1, 3].map(settledName)).toEqual([
    "Settled, no threads",
    "Settled, 1 thread",
    "Settled, 3 threads",
  ]);
});

test("a thread that cannot be opened says why", () => {
  const row = rowOf({ unavailable: "Fake agent is not installed." });

  expect(row).toContain('aria-disabled="true"');
  expect(row).toContain('data-tip="Fake agent is not installed. · Fake agent"');
});

test("a folded folder shows its count and its mark, an open one neither", () => {
  expect(sectionOf({ isCollapsed: true })).toContain('aria-label="shop, 2, Permission"');
  expect(sectionOf({ isCollapsed: true })).toContain("Waiting for you");
  expect(sectionOf({ isCollapsed: false })).toContain('aria-label="shop, 2"');
  expect(sectionOf({ isCollapsed: false })).not.toContain("Waiting for you");
  expect(sectionOf({ isCollapsed: false, count: 0 })).toContain("No threads");
});

test("the filter names what it lets through and searches the whole path", () => {
  expect(labelOf(FOLDERS)).toBe("Folders: demo");
  expect(labelOf(FOLDERS.map((one) => ({ ...one, isChosen: false })))).toBe("Filter by folder");

  expect(found(FOLDERS, "")).toEqual([
    "all",
    "p:/work/shop",
    "p:/work/demo",
    "p:/other/empty",
    "add",
  ]);

  expect(found(FOLDERS, " WORK ")).toEqual(["p:/work/shop", "p:/work/demo"]);
});

test("a folder is added to the filter and taken out of it", () => {
  expect(toggled(FOLDERS, "/work/shop")).toEqual(["/work/demo", "/work/shop"]);
  expect(toggled(FOLDERS, "/work/demo")).toEqual([]);
});
