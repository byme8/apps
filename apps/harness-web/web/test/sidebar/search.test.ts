import { beforeEach, expect, test, vi } from "vitest";

import type { Intent } from "../../src/link/types";

const told: Intent[] = [];

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: (intent: Intent) => told.push(intent) },
}));

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));
vi.stubGlobal("window", { addEventListener: () => undefined });
vi.stubGlobal("document", { activeElement: null, querySelector: () => null, body: null });

const { useSeen } = await import("../../src/link/store");
const { NOTHING } = await import("../../src/link/apply");
const { followSidebar } = await import("../../src/sidebar/follow");
const { enterFound, search, useSearch } = await import("../../src/sidebar/search/typed");

followSidebar();

function answered(text: string, isSettled = false, ...threads: number[]): void {
  const keys = threads.map((id) => `t:${id}`);

  const items = threads.map(
    (id) => [`t:${id}`, { kind: "thread", id, unavailable: null }] as const,
  );

  useSeen.setState({
    finding: { settled: 0, isSettled, search: text },
    listOrder: keys,
    listItems: new Map(items) as never,
  });
}

beforeEach(() => {
  useSeen.setState(NOTHING);
  useSearch.setState({ text: "", asked: null, isEntering: false });
  told.length = 0;
});

test("a late answer does not take back what was typed since", () => {
  search("l");
  search("lo");
  answered("l", false, 1);
  expect(useSearch.getState().text).toBe("lo");

  answered("lo", false, 1);
  expect(useSearch.getState()).toMatchObject({ text: "lo", asked: null });
});

test("a search that the core ends or knew before is in the field", () => {
  answered("login", false, 1);
  expect(useSearch.getState().text).toBe("login");

  search("logi");
  answered("", true);
  expect(useSearch.getState()).toMatchObject({ text: "", asked: null });
});

test("Enter waits for what was typed and then opens the first thread that was found", () => {
  answered("", false, 1, 2);
  search("two");
  enterFound();
  expect(told.map(({ kind }) => kind)).toEqual(["search"]);

  answered("two", false, 2);

  expect(told.slice(1)).toEqual([
    { kind: "open", thread: 2 },
    { kind: "search", text: "" },
  ]);
});

test("Enter without a search opens nothing", () => {
  answered("", false, 1, 2);
  enterFound();
  expect(told).toEqual([]);
});

test("Enter opens what is found when a letter and its removal came in one answer", () => {
  answered("two", false, 2);
  told.length = 0;
  search("twos");
  search("two");
  enterFound();

  expect(told.slice(2)).toEqual([
    { kind: "open", thread: 2 },
    { kind: "search", text: "" },
  ]);
});
