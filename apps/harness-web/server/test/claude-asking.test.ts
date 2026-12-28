import assert from "node:assert/strict";
import { test } from "node:test";

import type { PermissionResult } from "@anthropic-ai/claude-agent-sdk";

import type { ToolPatch } from "../src/protocol";
import { Asking } from "../src/providers/claude/permissions/asking";
import { REJECTED } from "../src/providers/claude/tools/result";
import { ToolCalls } from "../src/providers/claude/tools/calls";
import { FOLDER, recorder, toolResult, userMessage } from "./support/claude";

const COMMAND = { command: "rm -r build", description: "Remove the build" };

function asking() {
  const { events, sink } = recorder();
  const calls = new ToolCalls(FOLDER, sink);
  const own = new Asking(calls, () => false, sink);

  return { events, calls, own };
}

async function ask(own: Asking, signal = new AbortController().signal): Promise<PermissionResult> {
  const asked = { signal, toolUseID: "t1", suggestions: undefined };
  const result = await own.ask("Bash", COMMAND, asked as unknown as Parameters<Asking["ask"]>[2]);

  return result as PermissionResult;
}

function requestOf(events: { event: string; data?: unknown }[]): number {
  const found = events.find(({ event }) => event === "permission");

  return (found?.data as { request: number }).request;
}

test("a denied call is rejected, and the tool result shows it as rejected", async () => {
  // TEST_POINT: R9, a refusal reaches the agent as a denial and the card says rejected
  const { events, calls, own } = asking();
  const answered = ask(own);

  own.answer(requestOf(events), "deny");

  const result = await answered;

  assert.equal(result.behavior, "deny");
  assert.equal(result.behavior === "deny" && result.message, REJECTED);
  calls.finish(userMessage([toolResult("t1", REJECTED, true)]));

  const last = events.at(-1)?.data as ToolPatch;

  assert.equal(last.status, "rejected");
});

test("an answer allows the call, and an answer that was not offered is refused", async () => {
  // TEST_POINT: R9, the app never answers for the user and a bad answer leaves the request open
  const { events, own } = asking();
  const answered = ask(own);
  const request = requestOf(events);

  assert.throws(() => own.answer(request, "maybe"), { message: /not offered/ });
  own.answer(request, "allow");
  assert.deepEqual(await answered, { behavior: "allow" });
});

test("Stop denies every open request and tells the agent to stop", async () => {
  // TEST_POINT: R10, Stop answers open requests as cancelled and the agent must not go on
  const { own } = asking();
  const answered = ask(own);

  own.stop();

  assert.deepEqual(await answered, {
    behavior: "deny",
    message: "The user stopped the turn.",
    interrupt: true,
  });
});

test("a request the agent takes back is closed and its tool is withdrawn", async () => {
  // TEST_POINT: R9, a request that the agent no longer needs must not stay open for the user
  const { events, own } = asking();
  const abort = new AbortController();
  const answered = ask(own, abort.signal);

  abort.abort();

  const result = await answered;
  const names = events.map(({ event }) => event);

  assert.equal(result.behavior, "deny");
  assert.ok(names.includes("permissionClosed"));
  assert.ok((events.at(-1)?.data as ToolPatch).status === "withdrawn");
});
