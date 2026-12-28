import assert from "node:assert/strict";
import { test } from "node:test";

import type { ToolPatch } from "../src/protocol";
import { Messages } from "../src/providers/claude/messages";
import { ToolCalls } from "../src/providers/claude/tools/calls";
import {
  FOLDER,
  assistant,
  recorder,
  streamed,
  toolResult,
  toolUse,
  userMessage,
} from "./support/claude";

const LISTING = { command: "ls", description: "List files" };

function tools(events: { event: string; data?: unknown }[]): ToolPatch[] {
  return events.flatMap((heard) => (heard.event === "tool" ? [heard.data as ToolPatch] : []));
}

function started() {
  const { events, sink } = recorder();
  const calls = new ToolCalls(FOLDER, sink);

  calls.begin({ id: "t1", tool: "Bash", input: LISTING });

  return { events, calls };
}

test("a tool result with a null in its content is shown without it", () => {
  // TEST_POINT: the SDK can give null inside a result's content, which once ended the session
  const { events, calls } = started();
  const content = [null, { type: "text", text: "a.txt" }, null];

  calls.finish(userMessage([toolResult("t1", content)]));

  const [pending, done] = tools(events);

  assert.equal(pending?.status, "pending");
  assert.equal(done?.status, "completed");
  assert.deepEqual(done?.content, [{ kind: "text", value: "a.txt" }]);
});

test("a tool result whose content is null or only nulls has no content", () => {
  // TEST_POINT: an empty result must complete the tool call, not leave its card spinning
  const { events, calls } = started();

  calls.begin({ id: "t2", tool: "Bash", input: LISTING });
  calls.finish(userMessage([toolResult("t1", null), toolResult("t2", [null])]));

  const done = tools(events).filter(({ status }) => status === "completed");

  assert.equal(done.length, 2);

  assert.deepEqual(
    done.map(({ content }) => content),
    [[], []],
  );
});

test("a result with more than 200 parts shows 200 and says how many are left out", () => {
  // TEST_POINT: a huge result must not reach the app whole, and the cut must be said aloud
  const { events, calls } = started();
  const parts = Array.from({ length: 205 }, (_, at) => ({ type: "text", text: `line ${at}` }));

  calls.finish(userMessage([toolResult("t1", parts)]));

  const shown = tools(events).at(-1)?.content ?? [];

  assert.equal(shown.length, 201);
  assert.equal(shown.at(-1)?.value, "[Cut here: 5 more parts are not shown.]");
});

test("a subagent's own messages are not shown, only the call that started it", () => {
  // TEST_POINT: subagent work has no transcript of its own in the first release
  const { events, sink } = recorder();
  const calls = new ToolCalls(FOLDER, sink);
  const messages = new Messages(calls, sink);
  const parent = { description: "Look around", prompt: "Look" };

  messages.handle(assistant("m1", [toolUse("agent1", "Agent", parent)]));
  messages.handle(assistant("m2", [toolUse("inner1", "Bash", LISTING)], "agent1"));

  for (const message of streamed("m3", "inside the subagent", "agent1")) {
    messages.handle(message);
  }

  messages.handle(userMessage([toolResult("inner1", "x")], "agent1"));

  assert.deepEqual(
    tools(events).map(({ id }) => id),
    ["agent1"],
  );

  assert.ok(events.every(({ event }) => event !== "text"));
});

test("the pictures of a tool result go along with it", () => {
  // TEST_POINT: a picture the agent looks at is shown, and one that is too large is left out
  const { events, calls } = started();
  const image = (data: string) => ({ type: "image", source: { type: "base64", data } });
  const content = [image("iVBORw0="), image("x".repeat(10 * 1024 * 1024)), { type: "image" }];

  calls.finish(userMessage([toolResult("t1", content)]));

  const done = tools(events).at(-1);

  assert.deepEqual(done?.images, ["iVBORw0="]);
  assert.equal(done?.content?.length, 3);
});
