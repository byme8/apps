import assert from "node:assert/strict";
import { test } from "node:test";

import type { SessionMessage } from "@anthropic-ai/claude-agent-sdk";

import { RequestError } from "../src/protocol";
import {
  compare as claude,
  compareForFork as claudeForFork,
} from "../src/providers/claude/history/compare";
import { beginning } from "../src/providers/claude/session/beginning";
import {
  compare as fake,
  compareForFork as fakeForFork,
} from "../src/providers/fake/keeping/history";

const KNOWN = { session: "session-1", mark: "reply-1", sent: ["mine-1", "mine-2"] };

function said(type: "user" | "assistant", uuid: string): SessionMessage {
  const content = [{ type: "text", text: `The message ${uuid}` }];
  const message = { role: type, content };
  const own = { session_id: "session-1", parent_tool_use_id: null };

  return { type, uuid, message, ...own } as SessionMessage;
}

function chainOf(uuids: string[]): SessionMessage[] {
  return uuids.map((uuid) => said(uuid.startsWith("reply") ? "assistant" : "user", uuid));
}

function linesOf(uuids: string[]): { uuid: string; said?: string }[] {
  return uuids.map((uuid) =>
    uuid.startsWith("reply") ? { uuid } : { uuid, said: `The message ${uuid}` },
  );
}

const PROVIDERS = [
  {
    name: "claude",
    compare: (uuids: string[]) => claude(chainOf(uuids), KNOWN),
    fork: (uuids: string[]) => claudeForFork(chainOf(uuids), KNOWN),
  },
  {
    name: "fake",
    compare: (uuids: string[]) => fake(linesOf(uuids), KNOWN),
    fork: (uuids: string[]) => fakeForFork(linesOf(uuids), KNOWN),
  },
];

function refused(why: RegExp) {
  return (error: unknown) => {
    assert.ok(error instanceof RequestError);
    assert.equal(error.code, "sessionGone");
    assert.match(error.message, why);

    return true;
  };
}

for (const { name, compare, fork } of PROVIDERS) {
  test(`${name}: a fork ends before the first message that it does not know`, () => {
    // TEST_POINT: the thread may go on before its fork opens, and the fork must not see that
    const known = ["mine-1", "reply-1", "mine-2", "reply-2"];
    const found = { mark: "reply-2", read: ["mine-1", "mine-2"] };

    assert.deepEqual(fork(known), found);
    assert.deepEqual(fork([...known, "later", "reply-3"]), found);
    assert.throws(() => fork(["compacted", "reply-3"]), refused(/is missing/));
  });

  test(`${name}: a copy with only our messages after the mark is the same conversation`, () => {
    // TEST_POINT: R5, a session that only Harness wrote to is used again
    const found = compare(["mine-1", "reply-1", "mine-2", "reply-2"]);

    assert.deepEqual(found, { mark: "reply-2", read: ["mine-1", "mine-2"] });
  });

  test(`${name}: a foreign message after the mark means continued elsewhere`, () => {
    // TEST_POINT: R5 and D5, what was typed in a terminal is never taken over or written after
    const why = refused(/continued outside Harness/);

    assert.throws(() => compare(["mine-1", "reply-1", "typed-in-a-terminal", "reply-2"]), why);
    assert.throws(() => compare(["mine-1", "another-reply"]), why);
  });

  test(`${name}: an agent without a copy says that it is missing`, () => {
    // TEST_POINT: R5, a copy the agent deleted is told apart from one that changed
    assert.throws(() => compare([]), refused(/copy of the conversation is missing/));
  });
}

test("claude: a fork leaves the session it comes from alone", () => {
  // TEST_POINT: without a new id and forkSession the fork would write into the thread's session
  const resumed = { session: "new", mark: "reply-1", read: [] };
  const forked = { resume: "old", forkSession: true, sessionId: "new" };

  assert.deepEqual(beginning("new", undefined), { sessionId: "new" });
  assert.deepEqual(beginning("new", resumed), { resume: "new" });

  assert.deepEqual(beginning("new", { ...resumed, origin: { session: "old", cutAt: "reply-1" } }), {
    ...forked,
    resumeSessionAt: "reply-1",
  });
});
