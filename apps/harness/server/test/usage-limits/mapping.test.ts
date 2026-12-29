import assert from "node:assert/strict";
import { test } from "node:test";

import { claudeLimits, limitsOf } from "../../src/providers/claude/limits";
import { LiveLimits } from "../../src/providers/claude/live";
import type { LimitWindow } from "../../src/providers/provider";
import { withSilentCli } from "../support/cli";

const RESET = "2026-12-30T15:00:00+00:00";
const RESETS_AT = Date.parse(RESET);
const WEEK = { utilization: 60, resets_at: RESET };
const FABLE = { display_name: "Fable", utilization: 9, resets_at: RESET };
const PLAN = "Claude Ultra";

function answer(limits: object): object {
  return { rate_limits_available: true, subscription_type: "max", rate_limits: limits };
}

function windowsOf(limits: object, before: LimitWindow[] = []): LimitWindow[] {
  const told = limitsOf(answer(limits), PLAN, before).limits;

  assert.equal(told.kind, "windows");

  return told.kind === "windows" ? told.windows : [];
}

function spendOf(extra: object): number[] {
  return windowsOf({ extra_usage: extra }).map(({ used }) => used);
}

function modelWindow(id: string, resetsAt?: number): LimitWindow {
  return { id, kind: "weekly", label: id, used: 9, ...(resetsAt ? { resetsAt } : {}) };
}

test("an account without a session window has the week and the week of a model", () => {
  const told = answer({ five_hour: null, seven_day: WEEK, model_scoped: [FABLE] });
  const week = { kind: "weekly", resetsAt: RESETS_AT, minutes: 10_080 };

  assert.deepEqual(limitsOf(told, PLAN, []).limits, {
    kind: "windows",
    plan: PLAN,
    windows: [
      { ...week, id: "seven_day", label: "Weekly", used: 60 },
      { ...week, id: "seven_day_fable", label: "Weekly · Fable", used: 9, model: "fable" },
    ],
  });
});

test("a session window is told, and use is a whole number between 0 and 100", () => {
  const limits = { five_hour: { utilization: 37.6 }, seven_day: { utilization: 104 } };

  assert.deepEqual(
    windowsOf(limits).map(({ id, used }) => [id, used]),
    [
      ["five_hour", 38],
      ["seven_day", 100],
    ],
  );
});

test("an answer of another shape is refused, never read as numbers", () => {
  const others = [
    undefined,
    {},
    { rate_limits_available: "yes" },
    { rate_limits_available: true, rate_limits: null },
    answer({ seven_day: 60 }),
    answer({ seven_day: { ...WEEK, utilization: "60" } }),
    answer({ seven_day: { ...WEEK, resets_at: "soon" } }),
    answer({ seven_day: WEEK, model_scoped: {} }),
    answer({ seven_day: WEEK, model_scoped: [{ ...FABLE, display_name: undefined }] }),
  ];

  for (const other of others) {
    assert.throws(() => limitsOf(other, PLAN, []), { code: "agent" }, JSON.stringify(other));
  }
});

test("models that are not told stay until their reset, and an empty list drops them", () => {
  const later = modelWindow("later", Date.now() + 60_000);
  const over = modelWindow("over", Date.now() - 1);
  const open = modelWindow("open");

  assert.deepEqual(windowsOf({}, [later, over, open]), [later, open]);
  assert.deepEqual(windowsOf({ model_scoped: [] }, [later, over]), []);
});

test("the monthly spend is its share of the limit, or the told share without a limit", () => {
  const spent = { is_enabled: true, used_credits: 45, utilization: 12 };

  assert.deepEqual(spendOf({ ...spent, monthly_limit: 180 }), [25]);
  assert.deepEqual(spendOf({ ...spent, monthly_limit: 0 }), [12]);
  assert.deepEqual(spendOf({ ...spent, monthly_limit: null }), [12]);
  assert.deepEqual(spendOf({ ...spent, monthly_limit: 0, utilization: null }), []);
  assert.deepEqual(spendOf({ ...spent, monthly_limit: 180, is_enabled: false }), []);
});

test("an account without plan limits has none, and a plan that may not be read is an error", () => {
  const without = { rate_limits_available: false, rate_limits: null };

  assert.deepEqual(limitsOf({ ...without, subscription_type: null }, undefined, []).limits, {
    kind: "none",
  });

  assert.throws(() => limitsOf({ ...without, subscription_type: "max" }, PLAN, []), {
    code: "agent",
  });
});

test("a check of a Claude Code that never answers ends when it is stopped", async () => {
  await withSilentCli(async ({ path }) => {
    const stop = new AbortController();
    const check = claudeLimits(() => Promise.resolve(path), new LiveLimits())(stop.signal);

    setTimeout(() => stop.abort(new Error("stopped")), 200);
    await assert.rejects(check);
  });
});
