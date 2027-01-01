import type { IncomingMessage, ServerResponse } from "node:http";

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StreamableHTTPServerTransport } from "@modelcontextprotocol/sdk/server/streamableHttp.js";
import type { Transport } from "@modelcontextprotocol/sdk/shared/transport.js";

import type { Origin, ToolServer } from "../providers/tools/shared";

export type Meta = Record<string, unknown>;

export type Serving = {
  servers: ToolServer[];
  originOf: (meta: Meta) => Origin;
  experimental?: Record<string, object>;
};

const VERSION = "1.0.0";
const HIDDEN = { ui: { visibility: [] } };

function serverOf({ name, tools }: ToolServer, { originOf, experimental = {} }: Serving) {
  const server = new McpServer({ name, version: VERSION }, { capabilities: { experimental } });

  for (const { name: tool, about, input, readOnly, isHidden, call } of tools) {
    const looks = {
      description: about,
      inputSchema: input,
      annotations: { readOnlyHint: readOnly },
      ...(isHidden ? { _meta: HIDDEN } : {}),
    };

    server.registerTool(tool, looks, (given, { _meta: meta, signal }) =>
      call(given, { ...originOf(meta ?? {}), signal }),
    );
  }

  return server;
}

export type Exchange = { request: IncomingMessage; response: ServerResponse; body: unknown };

export async function serve(
  tools: ToolServer,
  serving: Serving,
  { request, response, body }: Exchange,
): Promise<void> {
  const server = serverOf(tools, serving);
  const transport = new StreamableHTTPServerTransport({ enableJsonResponse: true });

  response.on("close", () => void server.close());
  await server.connect(transport as Transport);
  await transport.handleRequest(request, response, body);
}
