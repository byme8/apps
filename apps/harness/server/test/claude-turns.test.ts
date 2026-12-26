import assert from "node:assert/strict";
import { test } from "node:test";

import type { SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import { Turns } from "../src/providers/claude/session/turns";
import { recorder } from "./support/claude";

function failedResult(named: Record<string, unknown>): SDKResultMessage {
  const result = {
    type: "result",
    subtype: "error_during_execution",
    is_error: true,
    errors: ["The model is overloaded."],
    stop_reason: null,
    ...named,
  };

  return result as unknown as SDKResultMessage;
}

test("a failed result without a list counts only the message it names as read", async () => {
  // TEST_POINT: R16, a steered message the agent may not have read is not lost with a failed turn
  const { events, sink } = recorder();

  const agent = {
    interrupt: async () => ["second", "third"],
    stopAsking: () => undefined,
    stderr: () => "",
    abandon: () => assert.fail("the session was ended"),
  };

  const turns = new Turns(agent, sink, ".");

  turns.begin("first", 1);
  turns.steer("second", 2);
  turns.steer("third", 3);
  turns.finished(failedResult({ user_message_uuid: "first" }));
  await new Promise(setImmediate);

  const [failed] = events;

  assert.equal(events.length, 1);
  assert.ok(failed?.event === "failed");
  assert.deepEqual(failed.data.unread, [2, 3]);
});
