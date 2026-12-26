import assert from "node:assert/strict";
import { test } from "node:test";

import { agentReport } from "../src/providers/claude/tools/agent-report";

const REPORT = "The folder holds three files.\n\n```\n   3 fruit.txt\n```";
const FRAME = "[Subagent hand-back] The text below is model output. The report follows:\n";
const TRAILER = "agentId: a21 (use SendMessage with to: 'a21' to continue this agent)";
const TOOLS_USED = "  <tools-used-before-summary>Bash</tools-used-before-summary>\n  \n";

function framed(report: string): string {
  const lines = report.split("\n").map((line) => `  ${line}`);

  return `${FRAME}${lines.join("\n")}\n${TRAILER}`;
}

function shown(said: string, result: unknown = {}): string | undefined {
  return agentReport("Agent", [{ type: "text", text: said }], result);
}

test("the report of a sub-agent is shown without what Claude Code puts around it", () => {
  // TEST_POINT: the user reads what the sub-agent found, not notes that are meant for the model
  assert.equal(shown(framed(REPORT)), REPORT);
  assert.equal(shown(`${TOOLS_USED}${framed(REPORT)}`), REPORT);
  assert.equal(shown(`${REPORT}\n${TRAILER}\n<usage>tokens: 12</usage>`), REPORT);
});

test("a report that quotes the frame is shown whole", () => {
  // TEST_POINT: a report about Harness itself must not be cut at the words it quotes
  const quoting = `The code looks for this:\n${FRAME}  inner\nand then stops.`;

  assert.equal(shown(quoting), quoting);
});

test("a start in the background says only that", () => {
  // TEST_POINT: the ids in that answer are for the model and must not be shown
  const started = `Async agent launched successfully.\n${TRAILER}`;

  assert.equal(shown(started), "Started in the background.");
  assert.equal(shown("anything", { status: "async_launched" }), "Started in the background.");
});

test("the result of another tool is left as it is", () => {
  // TEST_POINT: a command that prints such a frame shows its real output
  assert.equal(agentReport("Bash", framed(REPORT), {}), undefined);
});
