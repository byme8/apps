import { beforeEach, expect, test, vi } from "vitest";

import { useFolds, visible } from "../../src/conversation/folds";
import type { Intent, Run, Scope, Shape } from "../../src/link/types";
import { said } from "../scenes";

const intended: Intent[] = [];

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: vi.fn(), intend: (intent: Intent) => intended.push(intent) },
}));

const { askForBodies, toggle, toggleRun } = await import("../../src/conversation/folds");
const { useSeen } = await import("../../src/link/store");

const scope: Scope = { thread: 1, subAgent: null };
const run: Run = { first: 2, last: 4, text: "Ran 3 commands", tool: "execute" };
const shape: Shape = { runs: [run], ends: [] };
const order = [1, 2, 3, 4, 5];

function shown(): readonly number[] {
  return visible(useSeen.getState(), useFolds.getState());
}

beforeEach(() => {
  const rows = new Map(order.map((key) => [key, said("")]));

  intended.length = 0;
  useFolds.setState({ entries: new Set(), runs: new Map() });
  useSeen.setState({ scope, order, shape, rows, bodies: new Map() });
});

test("a closed run is its first entry", () => {
  expect(shown()).toEqual([1, 2, 5]);
});

test("a run that nothing folds gives the same list back", () => {
  useSeen.setState({ shape: { runs: [], ends: [] } });

  expect(shown()).toBe(order);
});

test("the choice of the user holds while a run grows", () => {
  toggleRun(run);
  expect(shown()).toEqual(order);

  const grown = { ...run, last: 6 };

  useSeen.setState({ order: [1, 2, 3, 4, 5, 6, 7], shape: { runs: [grown], ends: [] } });
  expect(shown()).toEqual([1, 2, 3, 4, 5, 6, 7]);

  toggleRun(grown);
  expect(shown()).toEqual([1, 2, 7]);
});

test("a run with an unfolded row is open, and stays open when that row folds", () => {
  useSeen.setState({ shape: { runs: [], ends: [] } });
  toggle(3);
  useSeen.setState({ shape });
  expect(shown()).toEqual(order);

  toggle(3);
  expect(shown()).toEqual(order);

  expect(intended).toEqual([
    { kind: "unfold", scope, entry: 3 },
    { kind: "fold", scope, entry: 3 },
  ]);
});

test("a run with an unfolded row can be closed", () => {
  useSeen.setState({ shape: { runs: [], ends: [] } });
  toggle(3);
  useSeen.setState({ shape });
  toggleRun(run);

  expect(shown()).toEqual([1, 2, 5]);
});

test("what is open belongs to one thread", () => {
  toggleRun(run);
  useSeen.setState({ scope: { thread: 2, subAgent: null } });
  expect(shown()).toEqual([1, 2, 5]);

  useSeen.setState({ scope });
  expect(shown()).toEqual(order);
});

test("only an open entry without a body is asked for again", () => {
  toggle(1);
  toggle(5);
  intended.length = 0;

  const body = { command: null, paths: [], fields: null, parts: [] };

  useSeen.setState({ bodies: new Map([[5, body]]) });
  askForBodies();

  expect(intended).toEqual([{ kind: "unfold", scope, entry: 1 }]);
});
