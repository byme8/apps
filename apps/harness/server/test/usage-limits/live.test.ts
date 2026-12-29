import assert from "node:assert/strict";
import { test } from "node:test";

import type { Query, SDKMessage, SDKRateLimitInfo } from "@anthropic-ai/claude-agent-sdk";

import type { Update } from "../../src/protocol";
import { Aside } from "../../src/providers/claude/aside";
import { LiveLimits } from "../../src/providers/claude/live";
import type { LimitWindow } from "../../src/providers/provider";
import { recorder } from "../support/claude";
import { inRoom, open, say } from "../support/room";

const RESET = 1_798_642_800;
const OF_A_MODEL = { rateLimitType: "seven_day_overage_included", resetsAt: RESET };

const FABLE: LimitWindow = {
  id: "seven_day_fable",
  kind: "weekly",
  label: "Weekly · Fable",
  model: "fable",
  minutes: 10_080,
  used: 9,
  resetsAt: 1,
};

const WEEKLY = { id: "seven_day", kind: "weekly", label: "Weekly", minutes: 10_080 };

function told(info: object, live = new LiveLimits()): Update[] {
  const { events, sink } = recorder();

  live.tell({ status: "allowed", ...info } as SDKRateLimitInfo, sink);

  return events;
}

function windowsOf(info: object, live?: LiveLimits): LimitWindow[] {
  return told(info, live).flatMap((update) =>
    update.event === "limits" ? update.data.windows : [],
  );
}

test("the window of an event has a share from 0 to 1 and its reset in seconds", () => {
  const week = { rateLimitType: "seven_day", utilization: 0.83, resetsAt: RESET };
  const session = { id: "five_hour", kind: "session", label: "Session", minutes: 300, used: 30 };

  assert.deepEqual(windowsOf(week), [{ ...WEEKLY, used: 83, resetsAt: RESET * 1_000 }]);
  assert.deepEqual(windowsOf({ rateLimitType: "five_hour", utilization: 0.3 }), [session]);
});

test("a session passes the event of a limit on, with nothing else of it", () => {
  const { events, sink } = recorder();
  const info = { status: "allowed_warning", rateLimitType: "seven_day", utilization: 0.83 };
  const message = { type: "rate_limit_event", rate_limit_info: info } as unknown as SDKMessage;

  new Aside(() => "", sink, new LiveLimits()).noticed(message, {} as Query);

  assert.deepEqual(events, [{ event: "limits", data: { windows: [{ ...WEEKLY, used: 83 }] } }]);
});

test("the week of a model is told once a check has named the model", () => {
  const live = new LiveLimits();
  const info = { ...OF_A_MODEL, utilization: 0.08 };

  assert.deepEqual(told(info, live), []);
  live.knows(FABLE);
  assert.deepEqual(windowsOf(info, live), [{ ...FABLE, used: 8, resetsAt: RESET * 1_000 }]);
  live.knows(undefined);
  assert.deepEqual(told(info, live), []);
});

test("an event without a share, of another window or of another shape tells nothing", () => {
  const others = [
    { rateLimitType: "seven_day", resetsAt: RESET },
    { rateLimitType: "overage", utilization: 0.5 },
    { rateLimitType: "seven_day_opus", utilization: 0.5 },
    { rateLimitType: "seven_day", utilization: "0.61" },
    { resetsAt: RESET, unifiedWindows: { seven_day: { utilization: 0.61, resetsAt: RESET } } },
  ];

  for (const other of others) {
    assert.deepEqual(told(other), [], JSON.stringify(other));
  }
});

test("the fake agent tells its session step by step, and the next check agrees", async () => {
  await inRoom(async (room) => {
    await open(room, 1);
    await say(room, 1, "limits");
    await room.client.idle(1);

    const used = room.client
      .eventsOf(1)
      .flatMap((heard) => (heard.event === "limits" ? heard.data.windows : []))
      .map((window) => window.used);

    assert.deepEqual(used, [70, 79, 82, 92]);

    const { limits } = (await room.client.call("limits", { harness: "fake" })) as {
      limits: { windows: LimitWindow[] };
    };

    assert.equal(limits.windows.find(({ id }) => id === "session")?.used, 92);
  });
});
