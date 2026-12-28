import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));
vi.stubGlobal("window", { addEventListener: () => undefined });
vi.stubGlobal("document", { activeElement: null, querySelector: () => null, body: null });

const { useSeen } = await import("../../src/link/store");
const { NOTHING } = await import("../../src/link/apply");
const cursor = await import("../../src/sidebar/cursor");
const { followSidebar } = await import("../../src/sidebar/follow");

const { currentOf, nearest, parentOf, sectionOf, setSpot, stepped, useCursor } = cursor;
const ORDER = ["f:/a", "t:1", "t:2", "f:/b", "t:3"];

function listed(order: string[], thread: number | null): void {
  const item = { kind: "section" } as never;

  useSeen.setState({
    listOrder: order,
    listItems: new Map(order.map((key) => [key, item])),
    scope: thread === null ? null : { thread, subAgent: null },
  });
}

followSidebar();

beforeEach(() => {
  useSeen.setState(NOTHING);
  setSpot(null);
  listed(ORDER, 1);
});

type Level = [key: string, level: number, isFolded?: boolean];

function treed(...rows: Level[]): void {
  const items = rows.map(([key, level, isFolded = false]) => {
    const placed = { isFolded };
    const thread = { kind: "thread", level, placed };

    return [key, level < 0 ? { kind: "group", isCollapsed: isFolded } : thread] as const;
  });

  useSeen.setState({ listOrder: rows.map(([key]) => key), listItems: new Map(items) as never });
}

const TREE: Level[] = [
  ["g:1", -1],
  ["t:1", 0],
  ["t:2", 1],
  ["t:3", 2],
  ["t:4", 1],
];

test("above a row stands the nearest one of a lower level, at last the group", () => {
  treed(...TREE);

  const { listOrder, listItems } = useSeen.getState();
  const above = ["g:1", "t:1", "t:3", "t:4"].map((key) => parentOf(listOrder, listItems, key));

  expect(above).toEqual([null, "g:1", "t:2", "t:1"]);
});

test("a row that gets hidden leaves the keys on what hides it, without a scroll", () => {
  treed(...TREE);
  setSpot("t:3");
  treed(["g:1", -1], ["t:1", 0, true]);
  expect(useCursor.getState()).toEqual({ spot: "t:1", isQuiet: true });

  treed(...TREE);
  setSpot("t:3");
  treed(["g:1", -1, true]);
  expect(useCursor.getState().spot).toBe("g:1");
});

test("the settled threads take the keys to the first one and give them back", () => {
  setSpot("t:2");
  useSeen.setState({ finding: { settled: 2, isSettled: true, search: "" } });
  expect(useCursor.getState().spot).toBe("f:/a");

  useSeen.setState({ finding: { settled: 2, isSettled: false, search: "" } });
  expect(useCursor.getState().spot).toBe("t:2");
});

test("a search takes the keys to its first thread and then to the open one", () => {
  setSpot("t:3");
  useSeen.setState({ finding: { settled: 0, isSettled: false, search: "log" } });
  expect(useCursor.getState().spot).toBe("t:1");

  useSeen.setState({ finding: { settled: 0, isSettled: false, search: "" } });
  expect(useCursor.getState().spot).toBeNull();
});

test("the keys stop at both ends and start at the first row", () => {
  expect(stepped(ORDER, "t:2", 1)).toBe("f:/b");
  expect(stepped(ORDER, "f:/a", -1)).toBe("f:/a");
  expect(stepped(ORDER, "t:3", 1)).toBe("t:3");
  expect(stepped(ORDER, null, 1)).toBe("f:/a");
  expect(stepped([], null, 1)).toBeNull();
});

test("a thread belongs to the folder above it", () => {
  expect(sectionOf(ORDER, "t:2")).toBe("f:/a");
  expect(sectionOf(ORDER, "t:3")).toBe("f:/b");
  expect(sectionOf(["t:1"], "t:1")).toBeNull();
});

test("a removed row leaves the keys on the one that took its place", () => {
  expect(nearest(ORDER, ["f:/a", "t:2", "f:/b", "t:3"], "t:1")).toBe("t:2");
  expect(nearest(ORDER, ["f:/a", "t:1", "t:2", "f:/b"], "t:3")).toBe("f:/b");
  expect(nearest(["f:/a", "t:1", "f:/b"], ["f:/a", "f:/b"], "t:1")).toBe("f:/a");
  expect(nearest(["f:/a", "t:1"], [], "t:1")).toBeNull();
});

test("the row for the keys is the last used one, else the open thread, else the first", () => {
  expect(currentOf(useSeen.getState(), "t:3")).toBe("t:3");
  expect(currentOf(useSeen.getState(), "t:9")).toBe("t:1");
  listed(ORDER, null);
  expect(currentOf(useSeen.getState(), null)).toBe("f:/a");
});

test("the keys follow a switched thread, not a reordered list", () => {
  listed(ORDER, 3);
  expect(useCursor.getState().spot).toBe("t:3");

  setSpot("t:2");
  listed(["f:/b", "t:3", "f:/a", "t:2", "t:1"], 3);
  expect(useCursor.getState().spot).toBe("t:2");
});

test("a folded folder takes the keys from its threads", () => {
  setSpot("t:2");
  listed(["f:/a", "f:/b", "t:3"], 3);
  setSpot("t:3");
  listed(["f:/a", "f:/b"], 3);
  expect(useCursor.getState().spot).toBe("f:/b");
});
