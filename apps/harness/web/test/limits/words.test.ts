import { expect, test } from "vitest";

import { momentOf, resetsIn } from "../../src/limits/time";
import { leftOf, toldOf } from "../../src/limits/words";
import type { AgentLimits, AllLimits, LimitWindow } from "../../src/link/types";

const NOW = new Date(2026, 11, 29, 15, 0).getTime();
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

const WEEK: LimitWindow = {
  id: "week",
  kind: "weekly",
  label: "Weekly",
  used: 60,
  resetsAt: null,
  minutes: null,
  model: null,
};

function agent(over: Partial<AgentLimits>): AgentLimits {
  const own = { id: "one", name: "One", colour: "#d97757", icon: null };

  return { ...own, isChecking: false, problem: null, reading: null, ...over };
}

function read(windows: LimitWindow[] | null, at = NOW): AgentLimits["reading"] {
  return { at, plan: null, windows };
}

function told(server: AllLimits["server"], ...agents: AgentLimits[]) {
  const { sections, notices, only } = toldOf({ server, agents }, NOW);

  return { sections: sections.map(({ id }) => id), notices, only };
}

test("a card shows what is left and when it starts again", () => {
  const resets = (left: number) => resetsIn({ ...WEEK, resetsAt: NOW + left }, NOW);

  expect(leftOf(WEEK)).toBe(40);
  expect(resets(2 * DAY + 3 * HOUR + MINUTE)).toBe("resets in 2d 3h");
  expect(resets(3 * HOUR + 5 * MINUTE)).toBe("resets in 3h 5m");
  expect(resets(5 * MINUTE)).toBe("resets in 5m");
  expect(resets(MINUTE - 1)).toBe("Resets momentarily");
  expect(resets(0)).toBe("resets now");
  expect(resetsIn(WEEK, NOW)).toBeNull();
});

test("one line stands alone when there is nothing to list", () => {
  const without = agent({ reading: read(null) });

  expect(told("starting").only).toBe("Checking limits…");
  expect(told("stopped", without).only).toBe("The agent server is not running.");
  expect(told("running").only).toBe("No agent is ready.");
  expect(told("running", without).only).toBe("No agent reports subscription limits.");
});

test("an agent has its section from the first check on, and one without limits is left out", () => {
  const others = [agent({ id: "two", reading: read([WEEK]) }), agent({ reading: read(null) })];

  expect(told("running", agent({ isChecking: true }), ...others)).toEqual({
    sections: ["one", "two"],
    notices: [],
    only: null,
  });
});

test("what cannot be shown is said, with the time of older numbers", () => {
  const failed = agent({ problem: "failed" });
  const older = { ...failed, reading: read([WEEK], NOW - HOUR) };
  const line = `One: Could not read limits. Shown as of ${momentOf(NOW - HOUR, NOW)}.`;

  expect(told("running", failed)).toEqual({
    sections: [],
    notices: ["One: Could not read limits."],
    only: null,
  });

  expect(told("running", older)).toEqual({ sections: ["one"], notices: [line], only: null });
  expect(told("running", agent({ problem: "signIn" })).notices).toEqual(["One: Not signed in."]);

  expect(told("running", agent({ reading: read([]) })).notices).toEqual([
    "One: No limits reported.",
  ]);

  expect(told("stopped", agent({ reading: read([WEEK]) }))).toEqual({
    sections: ["one"],
    notices: ["The agent server is not running."],
    only: null,
  });
});

test("the time of another day comes with the day", () => {
  const time = momentOf(NOW, NOW);

  expect(momentOf(NOW - DAY, NOW)).not.toBe(time);
  expect(momentOf(NOW - DAY, NOW).endsWith(time)).toBe(true);
});
