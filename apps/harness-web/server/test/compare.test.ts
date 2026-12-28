import assert from "node:assert/strict";
import { test } from "node:test";

import type { SessionMessage } from "@anthropic-ai/claude-agent-sdk";

import { RequestError } from "../src/protocol";
import { compare as claude } from "../src/providers/claude/history/compare";
import { compare as fake } from "../src/providers/fake/keeping/history";

const KNOWN = { session: "session-1", mark: "reply-1", sent: ["mine-1", "mine-2"] };

function said(type: "user" | "assistant", uuid: string): SessionMessage {
  const content = [{ type: "text", text: `The message ${uuid}` }];
  const message = { role: type, content };
  const own = { session_id: "session-1", parent_tool_use_id: null };

  return { type, uuid, message, ...own } as SessionMessage;
}

const PROVIDERS = [
  {
    name: "claude",
    compare: (uuids: string[]) => {
      const chain = uuids.map((uuid) => {
        return said(uuid.startsWith("reply") ? "assistant" : "user", uuid);
      });

      return claude(chain, KNOWN);
    },
  },
  {
    name: "fake",
    compare: (uuids: string[]) => {
      const lines = uuids.map((uuid) =>
        uuid.startsWith("reply") ? { uuid } : { uuid, said: `The message ${uuid}` },
      );

      return fake(lines, KNOWN);
    },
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

for (const { name, compare } of PROVIDERS) {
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
