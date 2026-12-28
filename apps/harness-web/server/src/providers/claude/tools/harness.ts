import { createSdkMcpServer } from "@anthropic-ai/claude-agent-sdk";

import type { About, Ask, HarnessCall } from "../../../protocol";
import { fieldsOf, text } from "../fields";
import { KIND_OF, SHOW_PAGE, toolsFor } from "./harness-tools";

const SERVER = "harness";
const PREFIX = `mcp__${SERVER}__`;

export const HARNESS_TOOLS = Object.keys(KIND_OF).map((name) => `${PREFIX}${name}`);

export const SHOW_PAGE_TOOL = `${PREFIX}${SHOW_PAGE}`;

const ANSWER_LINE = /^Thread (\d+): (.+)$/;

export function harnessKind(tool: string): HarnessCall["kind"] | undefined {
  return tool.startsWith(PREFIX) ? KIND_OF[tool.slice(PREFIX.length)] : undefined;
}

export function isHarnessTool(tool: string): boolean {
  return HARNESS_TOOLS.includes(tool);
}

function firstText(content: unknown): string {
  if (!Array.isArray(content)) {
    return text(content) ?? "";
  }

  const block = content.map(fieldsOf).find((item) => item.type === "text");

  return text(block?.text) ?? "";
}

export function aboutIn(content: unknown): About | undefined {
  const found = ANSWER_LINE.exec(firstText(content).split("\n", 1)[0] ?? "");
  const [, thread, title] = found ?? [];

  return thread && title ? { thread: Number(thread), title } : undefined;
}

export function harnessServers(ask: Ask) {
  const server = createSdkMcpServer({ name: SERVER, alwaysLoad: true, tools: toolsFor(ask) });

  return { [SERVER]: server };
}
