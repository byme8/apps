import { expect, test } from "vitest";

import { modelOf, rowsOf } from "../../src/details/limits/rows";
import type { AllLimits, LimitWindow, Options } from "../../src/link/types";

const NOW = new Date(2026, 11, 29, 15, 0).getTime();
const HOUR = 3_600_000;
const WEEK_MINUTES = 7 * 24 * 60;

type Told = Partial<LimitWindow>;

function week(told: Told = {}): LimitWindow {
  return {
    id: "week",
    kind: "weekly",
    label: "Weekly",
    used: 60,
    resetsAt: NOW + 24 * HOUR,
    minutes: WEEK_MINUTES,
    model: null,
    ...told,
  };
}

function limits(
  windows: LimitWindow[] | null,
  problem: "failed" | "signIn" | null = null,
): AllLimits {
  const reading = { at: NOW, plan: null, windows };
  const own = { name: "Fake", colour: "#000", icon: null, isChecking: false };

  return { server: "running", agents: [{ ...own, id: "fake", problem, reading }] };
}

function rows(all: AllLimits, model: string | null = null, agent = "fake") {
  return rowsOf(all, { agent, model }, NOW);
}

function toneAt(used: number, told: Told = {}) {
  return rows(limits([week({ used, ...told })]))[0]?.bar?.tone;
}

test("a row tells what is left, the reset and the pace", () => {
  expect(rows(limits([week()]))).toEqual([
    {
      id: "week",
      label: "Weekly",
      value: "40%",
      tip: expect.stringMatching(
        /^Weekly: 40% left\nResets tomorrow at .*00.*, in 1d 0h\nUnder pace$/,
      ),
      bar: { left: 40, even: 14, tone: "usual" },
    },
  ]);
});

test("the reset names the day unless it is today, and says when it is near or over", () => {
  const resetIn = (ms: number) =>
    rows(limits([week({ resetsAt: NOW + ms })]))[0]?.tip.split("\n")[1];

  expect(resetIn(2 * HOUR)).toMatch(/^Resets at \d.*, in 2h 0m$/);
  expect(resetIn(72 * HOUR)).toMatch(/^Resets \d.*, in 3d 0h$/);
  expect(resetIn(30_000)).toBe("Resets momentarily");
  expect(resetIn(0)).toBe("Resets now");
  expect(rows(limits([week({ resetsAt: null })]))[0]?.tip).toBe("Weekly: 40% left");
});

test("the bar warns from 20 percent left and is red from 10", () => {
  expect([79, 80, 89, 90, 100].map((used) => toneAt(used))).toEqual([
    "usual",
    "nearly",
    "nearly",
    "full",
    "full",
  ]);

  expect(toneAt(95, { resetsAt: null })).toBe("usual");
  expect(toneAt(95, { resetsAt: NOW - 1 })).toBe("usual");
});

test("the window of a model stands only in a thread with that model", () => {
  const all = limits([week(), week({ id: "fable", label: "Weekly · Fable", model: "fable" })]);
  const ids = (model: string | null) => rows(all, model).map(({ id }) => id);

  expect(ids("claude-fable-5-2[1m]")).toEqual(["week", "fable"]);
  expect(ids("opus")).toEqual(["week"]);
  expect(ids("default")).toEqual(["week"]);
  expect(ids(null)).toEqual(["week"]);
});

test("without numbers there is one row after a failure and none otherwise", () => {
  const failed = limits(null, "failed");
  const unread = { ...failed, agents: failed.agents.map((own) => ({ ...own, reading: null })) };

  expect(rows(unread)).toEqual([
    {
      id: "limits",
      label: "Limits",
      value: "Unavailable",
      tip: "Limits: Could not read limits.",
      bar: null,
    },
  ]);

  expect(rows(limits([week()], "failed")).map(({ value }) => value)).toEqual(["40%"]);
  expect(rows(limits(null))).toEqual([]);
  expect(rows(limits([week()]), null, "other")).toEqual([]);
});

test("the model is the one picked for the agent of the thread", () => {
  const options = {
    agent: "fake",
    own: [
      {
        id: "model",
        name: "Model",
        description: null,
        role: "model",
        worth: { kind: "choice", value: "large" },
        groups: [{ name: null, levels: [{ value: "large", name: "Large", description: null }] }],
      },
    ],
  } as unknown as Options;

  expect(modelOf(options, "fake")).toBe("large");
  expect(modelOf(options, "other")).toBeNull();
  expect(modelOf(null, "fake")).toBeNull();
});
