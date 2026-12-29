import assert from "node:assert/strict";
import { test } from "node:test";

import type { SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import { userMessage } from "../src/providers/claude/session/input";
import { readToEnd, startQuery } from "../src/providers/claude/session/query";
import { hideExpectedWarning } from "../src/providers/claude/session/warnings";
import { claudeSmall } from "../src/providers/claude/small";
import { HARNESS_TOOLS } from "../src/providers/claude/tools/harness";
import { READ_TOOL, SEARCH_TOOL } from "../src/providers/claude/tools/lookup";
import { type Line, withSilentCli } from "./support/cli";

async function* nothing(): AsyncIterable<SDKUserMessage> {}

function argumentAfter(lines: Line[], flag: string): string | undefined {
  const argv = lines.find((line) => line.argv)?.argv ?? [];
  const joined = argv.find((argument) => argument.startsWith(`${flag}=`));
  const at = argv.indexOf(flag);

  return joined?.slice(flag.length + 1) ?? (at < 0 ? undefined : argv[at + 1]);
}

test("the request to the small model is sent word for word", async () => {
  // TEST_POINT: review fix, a conversation that starts with a slash must not run as a command
  await withSilentCli(async (cli) => {
    const small = claudeSmall(async () => cli.path);
    const signal = new AbortController().signal;
    const question = { instructions: "Find the topics.", text: "/clear", form: {}, signal };

    await assert.rejects(small.answer(question));

    const sent = (await cli.heard()).find((line) => line.type === "user");

    assert.equal(sent?.client_composed, true);
  });
});

test("a session allows both look-up tools without a request", async () => {
  // TEST_POINT: R11, searching the own conversation never asks, in every permission mode
  await withSilentCli(async (cli) => {
    const running = startQuery({
      cli: cli.path,
      folder: process.cwd(),
      session: { sessionId: "8d3c1a52-6b0e-4f0e-9d5a-0f6f4f0b7a11" },
      input: nothing(),
      canUseTool: async () => ({ behavior: "deny", message: "not asked here" }),
      stderr: () => undefined,
      ask: { lookUp: async () => "", call: async () => ({ text: "", failed: true }) },
    });

    await readToEnd(running, () => undefined);
    running.close();

    const allowed = argumentAfter(await cli.heard(), "--allowedTools");

    assert.equal(allowed, [SEARCH_TOOL, READ_TOOL, ...HARNESS_TOOLS].join(","));
  });
});

test("only the expected warning of the SDK is hidden", () => {
  // TEST_POINT: the SDK's warning at each session start must not fill the output of probes
  const original = process.emitWarning;
  const shown: unknown[] = [];

  process.emitWarning = (warning: string | Error) => void shown.push(warning);
  hideExpectedWarning();

  try {
    process.emitWarning("expected", { code: "CLAUDE_SDK_CAN_USE_TOOL_SHADOWED" });
    process.emitWarning("with options", { code: "ANOTHER" });
    process.emitWarning("with words", "Warning", "THIRD");
  } finally {
    process.emitWarning = original;
  }

  assert.deepEqual(shown, ["with options", "with words"]);
});

test("the context is its own block in front of a slash command", () => {
  // TEST_POINT: stage 03 step 1, the command must still be at the start of its own text
  const message = { id: 1, uuid: "u1", text: "/review", images: [], context: "earlier" };

  const { content } = userMessage(message).message;

  assert.deepEqual(content, [
    { type: "text", text: "earlier" },
    { type: "text", text: "/review" },
  ]);
});
