import assert from "node:assert/strict";
import { test } from "node:test";

import type { Query } from "@anthropic-ai/claude-agent-sdk";

import { Usage } from "../src/providers/claude/usage";
import { recorder } from "./support/claude";

test("a reply that comes while the context is read has it read once more", async () => {
  // TEST_POINT: the context shown within a turn ends at the newest count, never at an older one
  const { events, sink } = recorder();
  const answers: ((used: number) => void)[] = [];

  const query = {
    getContextUsage: () =>
      new Promise((resolve) => {
        answers.push((totalTokens) => resolve({ totalTokens, rawMaxTokens: 200_000 }));
      }),
  } as unknown as Query;

  const usage = new Usage(sink);
  const reading = usage.read(query);

  void usage.read(query);
  void usage.read(query);
  assert.equal(answers.length, 1);

  answers[0]?.(10_000);
  await new Promise(setImmediate);

  answers[1]?.(20_000);

  await reading;

  assert.equal(answers.length, 2);

  assert.deepEqual(events, [
    { event: "usage", data: { used: 10_000, size: 200_000 } },
    { event: "usage", data: { used: 20_000, size: 200_000 } },
  ]);
});
