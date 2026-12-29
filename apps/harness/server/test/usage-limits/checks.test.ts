import assert from "node:assert/strict";
import { test } from "node:test";

import { LimitChecks } from "../../src/limits";
import type { Limits, Provider } from "../../src/providers/provider";
import { inRoom } from "../support/room";

const NONE: Limits = { kind: "none" };
const LONGEST_MS = 25_000;

type Asked = { signal: AbortSignal; answer: (limits: Limits) => void };

function agent(id: string) {
  const asked: Asked[] = [];

  const limits = (signal: AbortSignal): Promise<Limits> => {
    return new Promise((answer, reject) => {
      asked.push({ signal, answer });
      signal.addEventListener("abort", () => reject(signal.reason), { once: true });
    });
  };

  return { asked, provider: { definition: { id }, limits } as unknown as Provider };
}

async function withTimers(body: (due: (ms: number) => void) => Promise<void>): Promise<void> {
  const real = globalThis.setTimeout;
  const set: { run: () => void; ms: number }[] = [];

  globalThis.setTimeout = ((run: () => void, ms: number) => {
    set.push({ run, ms });

    return 0;
  }) as unknown as typeof setTimeout;

  try {
    await body((wanted) => {
      for (const { run } of set.filter(({ ms }) => ms === wanted)) {
        run();
      }
    });
  } finally {
    globalThis.setTimeout = real;
  }
}

test("whoever asks during a check gets its answer, and the next check starts anew", async () => {
  const { asked, provider } = agent("one");
  const other = agent("two");
  const checks = new LimitChecks([provider, other.provider]);
  const both = [checks.check("one"), checks.check("one")];

  void checks.check("two");
  assert.deepEqual([asked.length, other.asked.length], [1, 1]);
  asked[0]?.answer(NONE);
  assert.deepEqual(await Promise.all(both), [{ limits: NONE }, { limits: NONE }]);

  void checks.check("one");
  assert.equal(asked.length, 2);
});

test("a check that hangs ends after 25 seconds and stops the agent", async () => {
  await withTimers(async (due) => {
    const { asked, provider } = agent("one");
    const checks = new LimitChecks([provider]);
    const check = checks.check("one");

    due(LONGEST_MS);
    await assert.rejects(check, { code: "timeOut" });
    assert.equal(asked[0]?.signal.aborted, true);

    void checks.check("one");
    assert.equal(asked.length, 2);
  });
});

test("a server that stops ends its checks and tells nobody that they failed", async () => {
  const { asked, provider } = agent("one");
  const checks = new LimitChecks([provider]);
  let hasAnswer = false;

  const told = () => {
    hasAnswer = true;
  };

  void checks.check("one").then(told, told);
  await checks.stopAll();
  await new Promise((resolve) => setImmediate(resolve));

  assert.equal(asked[0]?.signal.aborted, true);
  assert.equal(hasAnswer, false);
});

test("the app asks for the limits of an agent without a thread", async () => {
  await inRoom(async ({ client }) => {
    const told = (await client.call("limits", { harness: "fake" })) as { limits: Limits };

    assert.equal(told.limits.kind, "windows");
    await assert.rejects(client.call("limits", { harness: "other" }), { code: "badRequest" });
    await assert.rejects(client.call("limits", {}), { code: "badRequest" });
  });
});
