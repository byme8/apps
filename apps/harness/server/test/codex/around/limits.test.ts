import assert from "node:assert/strict";
import { test } from "node:test";

import type { Limits } from "../../../src/providers/provider";
import { type CodexRoom, withCodex } from "../../support/codex/room";

const SESSION = { usedPercent: 12.4, windowDurationMins: 299, resetsAt: 1_800_000_000 };
const WEEKLY = { usedPercent: 40, windowDurationMins: 10_080, resetsAt: 1_800_500_000 };
const MONTHLY = { usedPercent: 130, windowDurationMins: 43_200 };
const ODD = { usedPercent: 1, windowDurationMins: 77 };

function told({ codex }: CodexRoom): void {
  const usual = { limitId: "codex", primary: SESSION, secondary: WEEKLY };
  const spark = { limitId: "spark", limitName: "Spark", primary: MONTHLY, secondary: ODD };

  codex.answers["account/rateLimits/read"] = () => ({
    rateLimits: { ...usual, planType: "pro" },
    rateLimitsByLimitId: { codex: usual, spark },
  });
}

async function limitsOf(room: CodexRoom): Promise<Limits> {
  const told = (await room.client.call("limits", { harness: "codex" })) as { limits: Limits };

  return told.limits;
}

test("the windows of a subscription are named by their length", async () => {
  await withCodex(async (room) => {
    told(room);

    const limits = await limitsOf(room);

    assert.ok(limits.kind === "windows");
    assert.equal(limits.plan, "pro");

    assert.deepEqual(
      limits.windows.map(({ id, kind, label, used }) => [id, kind, label, used]),
      [
        ["codex:primary", "session", "Session", 12],
        ["codex:secondary", "weekly", "Weekly", 40],
        ["spark:primary", "monthly", "Monthly · Spark", 100],
        ["spark:secondary", "other", "Secondary usage · Spark", 1],
      ],
    );

    assert.equal(limits.windows[0]?.resetsAt, 1_800_000_000_000);
  });
});

test("an update during a turn keeps what it does not say", async () => {
  await withCodex(async (room) => {
    told(room);
    await limitsOf(room);
    await room.open();

    room.codex.tell("account/rateLimits/updated", {
      rateLimits: { limitId: "codex", primary: { usedPercent: 55 } },
    });

    const { windows } = await room.next("limits");

    assert.deepEqual(
      windows.map(({ id, kind, used, resetsAt }) => [id, kind, used, resetsAt]),
      [
        ["codex:primary", "session", 55, 1_800_000_000_000],
        ["codex:secondary", "weekly", 40, 1_800_500_000_000],
      ],
    );
  });
});

test("an API key has no limits to show, and they are not asked for", async () => {
  await withCodex(async (room) => {
    told(room);

    room.codex.answers["account/read"] = () => {
      return { account: { type: "apiKey" }, requiresOpenaiAuth: true };
    };

    assert.deepEqual(await limitsOf(room), { kind: "none" });
    assert.deepEqual(room.codex.requests("account/rateLimits/read"), []);
  });
});
