import assert from "node:assert/strict";
import { test } from "node:test";

import type { SDKRateLimitInfo } from "@anthropic-ai/claude-agent-sdk";

import { claudeLimits } from "../../src/providers/claude/limits";
import { LiveLimits } from "../../src/providers/claude/live";
import { recorder } from "../support/claude";
import { withUsageCli } from "../support/cli";

const RESET = "2099-12-30T15:00:00.000Z";
const LATER = Date.parse("2099-12-31T15:00:00.000Z");
const FABLE = { display_name: "Fable", utilization: 88, resets_at: RESET };

function answer(models?: object[]): object {
  const scoped = models ? { model_scoped: models } : {};

  return { rate_limits_available: true, subscription_type: "max", rate_limits: scoped };
}

function eventOf(live: LiveLimits, utilization: number): number {
  const { events, sink } = recorder();
  const type = { rateLimitType: "seven_day_overage_included", resetsAt: LATER / 1_000 };

  live.tell({ status: "allowed_warning", ...type, utilization } as SDKRateLimitInfo, sink);

  return events.length;
}

async function checking(
  answers: object[],
  body: (check: () => Promise<unknown>, live: LiveLimits) => Promise<void>,
): Promise<void> {
  await withUsageCli(answers, async (path) => {
    const live = new LiveLimits();
    const limits = claudeLimits(() => Promise.resolve(path), live);

    const check = async (): Promise<unknown> => {
      const told = await limits(new AbortController().signal);

      return told.kind === "windows" && told.windows.map(({ used, resetsAt }) => [used, resetsAt]);
    };

    await body(check, live);
  });
}

test("a check names the model of live updates, and one without models keeps the name", async () => {
  const answers = [answer([FABLE]), answer(), answer([])];

  await checking(answers, async (check, live) => {
    assert.equal(eventOf(live, 0.9), 0);
    await check();
    assert.equal(eventOf(live, 0.9), 1);
    await check();
    assert.equal(eventOf(live, 0.9), 1);
    await check();
    assert.equal(eventOf(live, 0.9), 0);
  });
});

test("of two models none is named, also when only one of them tells its share", async () => {
  const other = { ...FABLE, display_name: "Other" };
  const answers = [answer([FABLE, other]), answer([FABLE, { ...other, utilization: null }])];

  await checking(answers, async (check, live) => {
    await check();
    assert.equal(eventOf(live, 0.9), 0);
    await check();
    assert.equal(eventOf(live, 0.9), 0);
  });
});

test("a check without models keeps the later live share, and one with them wins", async () => {
  const at = Date.parse(RESET);
  const answers = [answer([FABLE]), answer(), answer(), answer([FABLE]), answer()];

  await checking(answers, async (check, live) => {
    assert.deepEqual(await check(), [[88, at]]);
    eventOf(live, 0.93);
    assert.deepEqual(await check(), [[93, LATER]]);
    assert.deepEqual(await check(), [[93, LATER]]);
    assert.deepEqual(await check(), [[88, at]]);
    assert.deepEqual(await check(), [[88, at]]);
  });
});
