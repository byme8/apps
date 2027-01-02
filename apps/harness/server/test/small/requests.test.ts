import assert from "node:assert/strict";
import { test } from "node:test";

import type { SmallPurpose } from "../../src/calls";
import type { Provider } from "../../src/providers/provider";
import { SmallRequests } from "../../src/small";

const QUESTION = { harness: "slow", instructions: "", text: "", form: {} };
const SOON_MS = 5;

function slowRequests(): SmallRequests {
  const small = { answer: () => new Promise(() => undefined) };

  return new SmallRequests([{ definition: { id: "slow" }, small } as unknown as Provider]);
}

function ask(requests: SmallRequests, thread: number, purpose: SmallPurpose): Promise<string> {
  const asked = requests.ask({ ...QUESTION, thread, purpose });

  return asked.then(
    () => "answered",
    (error: Error) => error.message,
  );
}

async function withShortTimers(body: () => Promise<void>): Promise<number[]> {
  const real = globalThis.setTimeout;
  const limits: number[] = [];

  globalThis.setTimeout = ((run: () => void, limit: number) => {
    limits.push(limit);

    return real(run, SOON_MS);
  }) as typeof setTimeout;

  try {
    await body();
  } finally {
    globalThis.setTimeout = real;
  }

  return limits;
}

test("one thread has one request for each purpose, and stopping one leaves the other", async () => {
  const requests = slowRequests();
  const topics = ask(requests, 1, "topics");
  const sorting = ask(requests, 1, "sorting");

  assert.match(await ask(requests, 1, "sorting"), /already running/);
  requests.stop(1, "sorting");
  assert.match(await sorting, /was stopped/);
  assert.match(await ask(requests, 1, "topics"), /already running/);

  const again = ask(requests, 1, "sorting");

  requests.stop(1, "topics");
  requests.stop(1, "sorting");
  assert.match(await topics, /was stopped/);
  assert.match(await again, /was stopped/);
});

test("sorting has 30 seconds and the topics of a talk have 120", async () => {
  const limits = await withShortTimers(async () => {
    const requests = slowRequests();

    assert.match(await ask(requests, 1, "sorting"), /did not answer in time/);
    assert.match(await ask(requests, 1, "topics"), /did not answer in time/);
  });

  assert.deepEqual(limits, [30_000, 120_000]);
});
