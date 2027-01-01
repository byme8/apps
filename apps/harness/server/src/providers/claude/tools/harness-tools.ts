import { createSdkMcpServer, tool } from "@anthropic-ai/claude-agent-sdk";

import type { Origin, ToolServer } from "../../tools/shared";

export function nameIn(server: string, name: string): string {
  return `mcp__${server}__${name}`;
}

export function serversOf(
  { name: server, tools, timeout }: ToolServer,
  originOf: (extra: unknown) => Origin = () => ({}),
) {
  const wrapped = tools.map(({ name, about, input, readOnly, call }) => {
    const more = readOnly === undefined ? undefined : { annotations: { readOnlyHint: readOnly } };

    return tool(name, about, input, (given, extra) => call(given, originOf(extra)), more);
  });

  const limit = timeout === undefined ? {} : { timeout };

  return {
    [server]: createSdkMcpServer({ name: server, alwaysLoad: true, ...limit, tools: wrapped }),
  };
}
