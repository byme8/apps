import { expect, test } from "vitest";

import { evenOf, paceOf } from "../../src/limits/pace";
import { resetsIn } from "../../src/limits/time";
import { leftOf, linesOf, spokenOf } from "../../src/limits/words";
import type { LimitWindow } from "../../src/link/types";

const NOW = new Date(2026, 11, 29, 15, 0).getTime();
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const WEEK_MINUTES = 7 * 24 * 60;
const SESSION_MINUTES = 300;

const WEEK: LimitWindow = {
  id: "weekly",
  kind: "weekly",
  label: "Weekly",
  used: 60,
  resetsAt: NOW + DAY,
  minutes: WEEK_MINUTES,
  model: null,
};

const FABLE: LimitWindow = {
  ...WEEK,
  id: "weekly_fable",
  label: "Weekly · Fable",
  used: 9,
  model: "fable",
};

function session(used: number, passed: number) {
  const left = (SESSION_MINUTES * MINUTE * (100 - passed)) / 100;

  return { used, resetsAt: NOW + left, minutes: SESSION_MINUTES };
}

function tomorrow(): string {
  const at = new Date(NOW).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });

  return `tomorrow at ${at} · in 1d 0h`;
}

test("the example of the spec says what its table says", () => {
  const shown = [WEEK, FABLE].map((window) => ({
    left: leftOf(window),
    reset: resetsIn(window, NOW),
    even: evenOf(window, NOW),
    pace: paceOf(window, NOW),
  }));

  const same = { reset: "resets in 1d 0h", even: 14, pace: "under" };

  expect(shown).toEqual([
    { left: 40, ...same },
    { left: 91, ...same },
  ]);

  expect(linesOf(WEEK, NOW)).toEqual([
    ["Left", "40%"],
    ["Resets", tomorrow()],
    ["Even pace", "14% left by now"],
  ]);

  expect(spokenOf(WEEK, NOW)).toBe("Weekly: 40% left, 14% of the window left, resets in 1d 0h");
});

test("five points from the passed share are on pace, and just beyond are not", () => {
  for (let passed = 5; passed <= 94; passed += 1) {
    const paces = [-6, -5, 0, 5, 6].map((gap) => {
      return paceOf(session(Math.max(0, passed + gap), passed), NOW);
    });

    expect(paces).toEqual([passed === 5 ? "on" : "under", "on", "on", "on", "ahead"]);
  }

  const { resetsAt, minutes } = session(55, 50);

  expect(paceOf({ used: 55, resetsAt: resetsAt + 1, minutes }, NOW)).toBe("ahead");
  expect(paceOf({ used: 45, resetsAt: resetsAt - 1, minutes }, NOW)).toBe("under");
});

test("before its start nothing of a window has passed", () => {
  const early = { resetsAt: NOW + 6 * HOUR, minutes: SESSION_MINUTES };

  expect(evenOf(early, NOW)).toBe(100);
  expect(paceOf({ ...early, used: 5 }, NOW)).toBe("on");
  expect(paceOf({ ...early, used: 6 }, NOW)).toBe("ahead");
});

test("after the reset, and without a reset or a length, there is no pace", () => {
  const without = [
    { ...WEEK, resetsAt: NOW },
    { ...WEEK, resetsAt: NOW - MINUTE },
    { ...WEEK, resetsAt: null },
    { ...WEEK, minutes: null },
  ];

  expect(without.map((window) => evenOf(window, NOW))).toEqual(Array(4).fill(null));
  expect(without.map((window) => paceOf(window, NOW))).toEqual(Array(4).fill(null));
  expect(paceOf({ ...WEEK, resetsAt: NOW + 1 }, NOW)).toBe("under");
});

test("a line without a value is left out, and the bar says no more than it knows", () => {
  const bare = { ...WEEK, resetsAt: null };

  expect(linesOf(bare, NOW)).toEqual([["Left", "40%"]]);
  expect(spokenOf(bare, NOW)).toBe("Weekly: 40% left");
  expect(spokenOf({ ...WEEK, resetsAt: NOW }, NOW)).toBe("Weekly: 40% left, resets now");
  expect(spokenOf({ ...WEEK, minutes: null }, NOW)).toBe("Weekly: 40% left, resets in 1d 0h");
});

test("the day of a reset is named as far as it has a name", () => {
  const resets = (days: number) => {
    const [, value = ""] = linesOf({ ...WEEK, resetsAt: NOW + days * DAY }, NOW)[1] ?? [];

    return value.split(" · ")[0];
  };

  const time = resets(0) ?? "";

  expect(resets(1)).toBe(`tomorrow at ${time}`);
  expect(resets(-1)).toBe(`yesterday at ${time}`);
  expect(resets(2)?.endsWith(` ${time}`)).toBe(true);
  expect(resets(2)).not.toContain("2026");
  expect(resets(5)).toMatch(/27/);
});
