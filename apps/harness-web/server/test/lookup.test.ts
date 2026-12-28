import assert from "node:assert/strict";
import { test } from "node:test";

import { Lookups } from "../src/lookup";
import type { LookUp, Update } from "../src/protocol";

const WHAT: LookUp = { kind: "search", words: "walrus" };
const LIMIT_MS = 10_000;

type Timer = { run: () => void; ms: number };

function capturingTimers(body: (timers: Timer[]) => Promise<void>): Promise<void> {
  const real = globalThis.setTimeout;
  const timers: Timer[] = [];

  globalThis.setTimeout = ((run: () => void, ms: number) => {
    timers.push({ run, ms });

    return real(() => undefined, 0);
  }) as typeof setTimeout;

  return body(timers).finally(() => {
    globalThis.setTimeout = real;
  });
}

function lookupsSending(): { lookups: Lookups; sent: (Update & { thread: number })[] } {
  const sent: (Update & { thread: number })[] = [];

  return { sent, lookups: new Lookups((update) => sent.push(update)) };
}

function numberOf(update: (Update & { thread: number }) | undefined): number {
  assert.ok(update?.event === "lookUp");

  return update.data.lookup;
}

test("a call without an answer ends after its time, and a late answer is ignored", async () => {
  // TEST_POINT: stage 05 step 7, a turn must not hang on an app that does not answer
  await capturingTimers(async (timers) => {
    const { lookups, sent } = lookupsSending();
    const asked = lookups.ask(1, WHAT);
    const [timer] = timers;

    assert.equal(timer?.ms, LIMIT_MS);
    timer.run();
    await assert.rejects(asked, /did not answer in time/);

    lookups.found(1, numberOf(sent[0]), "too late");
  });
});

test("an answer counts only for the thread that asked, and closing fails the call", async () => {
  // TEST_POINT: R11, one thread never gets what another looked up
  const { lookups, sent } = lookupsSending();
  const first = lookups.ask(1, WHAT);

  lookups.found(2, numberOf(sent[0]), "of another thread");
  lookups.found(1, numberOf(sent[0]), "its own");

  assert.equal(await first, "its own");

  const second = lookups.ask(1, WHAT);

  lookups.drop(1);
  await assert.rejects(second, /was closed/);
});
