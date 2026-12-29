import assert from "node:assert/strict";
import { test } from "node:test";

import type { Query, SDKMessage, SessionMessage } from "@anthropic-ai/claude-agent-sdk";

import { Usage } from "../src/providers/claude/usage";
import { summariesIn, summaryAfter } from "../src/providers/claude/history/summary";
import { Messages } from "../src/providers/claude/messages";
import { ToolCalls } from "../src/providers/claude/tools/calls";
import { FOLDER, recorder } from "./support/claude";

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

async function toldWith(more: object): Promise<unknown> {
  const { events, sink } = recorder();
  const answer = { totalTokens: 10_000, rawMaxTokens: 200_000, ...more };

  await new Usage(sink).read({ getContextUsage: async () => answer } as unknown as Query);

  return events[0]?.data;
}

test("the size at which the agent compacts is told only when it does so by itself", async () => {
  const at = { autoCompactThreshold: 167_000 };
  const plain = { used: 10_000, size: 200_000 };

  assert.deepEqual(await toldWith({ ...at, isAutoCompactEnabled: true }), {
    ...plain,
    compactsAt: 167_000,
  });

  assert.deepEqual(await toldWith({ ...at, isAutoCompactEnabled: false }), plain);
  assert.deepEqual(await toldWith({ isAutoCompactEnabled: true }), plain);
});

test("a compaction is told with its size and with who began it", () => {
  const { events, sink } = recorder();
  const messages = new Messages(new ToolCalls(FOLDER, sink), sink);

  for (const trigger of ["auto", "manual"]) {
    messages.handle({
      type: "system",
      subtype: "compact_boundary",
      uuid: "c1",
      compact_metadata: { trigger, pre_tokens: 24_027, post_tokens: 499 },
    } as unknown as SDKMessage);
  }

  assert.deepEqual(events, [
    { event: "compacted", data: { id: "c1", automatic: true, before: 24_027 } },
    { event: "compacted", data: { id: "c1", automatic: false, before: 24_027 } },
  ]);
});

test("the compacted context is the message right after the boundary", () => {
  const entry = (type: string, uuid: string, content?: unknown) =>
    ({ type, uuid, message: { content } }) as unknown as SessionMessage;

  const boundary = entry("system", "c1");

  const blocks = [
    { type: "text", text: "One" },
    { type: "text", text: "Two" },
  ];

  assert.equal(summaryAfter([boundary, entry("user", "u1", "Kept")], "c1"), "Kept");
  assert.equal(summaryAfter([boundary, entry("user", "u1", blocks)], "c1"), "One\n\nTwo");

  // TEST_POINT: a summary that was not read in time is told when the session is opened again
  assert.deepEqual(
    summariesIn([entry("user", "u0", "Old"), boundary, entry("user", "u1", "Kept")]),
    [{ id: "c1", text: "Kept" }],
  );

  assert.equal(summaryAfter([boundary], "c1"), undefined);
  assert.equal(summaryAfter([entry("user", "u1", "Kept")], "c1"), undefined);
});
