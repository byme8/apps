import assert from "node:assert/strict";
import { test } from "node:test";

import type { SDKMessage, SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import { Turns } from "../src/providers/claude/session/turns";
import { recorder, userMessage } from "./support/claude";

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

test("a steered message is told as read when Claude repeats it, the prompt is not", () => {
  // TEST_POINT: the app shows when a steered message was delivered
  const { events, sink } = recorder();

  const agent = {
    interrupt: async () => [],
    stopAsking: () => undefined,
    stderr: () => "",
    abandon: () => assert.fail("the session was ended"),
  };

  const turns = new Turns(agent, sink, ".");

  const repeated = (uuid: string): SDKMessage => {
    return { ...userMessage("text"), uuid, isReplay: true } as SDKMessage;
  };

  turns.begin("first", 1);
  turns.steer("second", 2);
  turns.noticed(repeated("first"));
  turns.noticed(repeated("unknown"));
  assert.deepEqual(events, []);

  turns.noticed(repeated("second"));
  assert.deepEqual(events, [{ event: "read", data: { message: 2 } }]);
});
