import { createSdkMcpServer, tool } from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";

import type { Ask, LookUp } from "../../../protocol";

const SERVER = "harness_conversation";
const SEARCH = "search_conversation";
const READ = "read_conversation";

export const SEARCH_TOOL = `mcp__${SERVER}__${SEARCH}`;
export const READ_TOOL = `mcp__${SERVER}__${READ}`;
export const LOOK_UP_TOOLS = [SEARCH_TOOL, READ_TOOL];

const ABOUT_SEARCH =
  "Search the earlier entries of this conversation, as the app the user works in keeps them. " +
  "An entry matches when it holds every word; case is ignored. The newest matches come first, " +
  "each with its position and the text around it.";

const ABOUT_READ =
  "Read whole entries of this conversation, tool input and output included, " +
  "from a position on.";

const READ_ONLY = { annotations: { readOnlyHint: true } };

async function answered(ask: Ask, what: LookUp) {
  try {
    return { content: [{ type: "text" as const, text: await ask.lookUp(what) }] };
  } catch (error) {
    const text = error instanceof Error ? error.message : "The conversation could not be read.";

    return { content: [{ type: "text" as const, text }], isError: true };
  }
}

function serverFor(ask: Ask) {
  const search = tool(
    SEARCH,
    ABOUT_SEARCH,
    { words: z.string().describe("Words that all occur in the entry") },
    ({ words }) => answered(ask, { kind: "search", words }),
    READ_ONLY,
  );

  const read = tool(
    READ,
    ABOUT_READ,
    {
      position: z.number().int().min(0).describe("The position of the first entry to read"),
      count: z.number().int().min(1).describe("How many entries to read"),
      from: z
        .number()
        .int()
        .min(0)
        .optional()
        .describe("Where to go on inside the first entry, as an earlier answer said"),
    },
    ({ position, count, from }) => {
      const rest = from === undefined ? {} : { from };

      return answered(ask, { kind: "read", position, count, ...rest });
    },
    READ_ONLY,
  );

  return createSdkMcpServer({ name: SERVER, alwaysLoad: true, tools: [search, read] });
}

export function lookUpServers(ask: Ask) {
  return { [SERVER]: serverFor(ask) };
}
