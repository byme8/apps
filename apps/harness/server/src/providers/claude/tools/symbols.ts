import {
  type HookCallback,
  type HookCallbackMatcher,
  createSdkMcpServer,
  tool,
} from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";

import type { Ask, Called } from "../../../protocol";
import { type LookCall, SYMBOL_CARDS, type SymbolCall } from "../../../symbols";
import { type Fields, fieldsOf, text } from "../fields";
import { askSymbols } from "../permissions/unread";

const SERVER = "harness_symbols";
const PREFIX = `mcp__${SERVER}__`;
const CALL_ID = "claudecode/toolUseId";

const KIND_OF: Record<string, SymbolCall["kind"]> = {
  [`${PREFIX}outline`]: "outline",
  [`${PREFIX}read`]: "readSymbol",
  [`${PREFIX}search`]: "searchSymbols",
  [`${PREFIX}uses`]: "symbolUses",
};

export const SYMBOL_TOOLS = Object.keys(KIND_OF);

export const SYMBOL_TOOL_CARDS = Object.fromEntries(
  Object.entries(KIND_OF).map(([name, kind]) => [name, SYMBOL_CARDS[kind]]),
);

const NO_FOLDER: Called = {
  text: "Harness does not know in which folder this call was made, so nothing was read.",
  failed: true,
};

export const ABOUT_SYMBOLS =
  "This project has symbol tools for its Rust and TypeScript source. outline shows what is in " +
  "a folder or a file, without bodies, and read gives one symbol by its address, path#Name, " +
  "for example src/server/link.rs#Link::serve. search finds symbols by name, and uses lists " +
  "the symbols whose text holds a name or a text as a whole word. To look at source code " +
  "start with search if you know a name or a part of it, with uses for who calls or mentions " +
  "something, and with outline to see what is there; then read only the symbols you need. To " +
  "change source code use edit with the addresses and marks that read gave, also for new " +
  "files. Paths are relative to the folder you work in. They all see the files as they are " +
  "now, and only edit may need approval. For other kinds of files use your other tools.";

const ABOUT_OUTLINE =
  "Show what source files hold, without the bodies. A folder gives all files in it and in the " +
  "folders below it, with their symbol counts; a file gives its symbols, each with its name, " +
  "kind, line count and first line. The address of a symbol is path#name. Without paths it " +
  "shows the folder you work in.";

const ABOUT_READ =
  "Read one symbol of a source file: a function, method, type, constant or macro, with the " +
  "comments and attributes above it. A container, such as an impl, a trait, a class or a mod, " +
  "gives its header, its fields and the outline of its members; read a member for its body.";

const ABOUT_SEARCH =
  "Find symbols by name, best match first: exact names, then names that contain the query, or " +
  "the closest names if none does. Each row is address · kind · lines · first line. It looks " +
  "only at names; for a text inside the code take uses. The first line of the answer counts " +
  "the symbols. It gives 25 at a time: ask with a longer or qualified name, such as " +
  "Link::serve, before you take the next page.";

const ABOUT_USES =
  "List the symbols whose text holds a name or any other text as a whole word, letter for " +
  "letter: land does not find landing or on_land. Each row is address · kind · line (+ " +
  "further lines): the line that matches. The first line of the answer counts the symbols; " +
  "“39 partial” there means that 39 more hold it only inside a longer word, and partial: true " +
  "lists them too. It goes by text, so it does not tell namesakes apart: read a symbol to see " +
  "which one it means. It gives 25 at a time: ask with a longer or qualified text, such as " +
  "falling::land, before you take the next page.";

const READ_ONLY = { annotations: { readOnlyHint: true } };

const FROM = "The character to go on from: “next from” at the end of a long answer";

const FROM_ROW =
  "The row to go on from: “next from” in the first line, with the rest of the call unchanged";

function from(about = FROM) {
  return z.number().int().min(0).optional().describe(about);
}

export function symbolKind(name: string): SymbolCall["kind"] | undefined {
  return KIND_OF[name];
}

export function symbolPaths(name: string, input: Fields): string[] {
  switch (symbolKind(name)) {
    case "outline":
      return Array.isArray(input.paths) ? input.paths.flatMap((path) => text(path) ?? []) : [];
    case "readSymbol": {
      const path = text(input.address)?.split("#", 1)[0];

      return path ? [path] : [];
    }
    default:
      return [];
  }
}

function answered({ text: value, failed }: Called) {
  return { content: [{ type: "text" as const, text: value }], isError: failed };
}

export function callId(extra: unknown): string | undefined {
  return text(fieldsOf(fieldsOf(extra)._meta)[CALL_ID]);
}

export class Folders {
  private readonly noted = new Map<string, string>();

  readonly note: HookCallback = async (input) => {
    if (input.hook_event_name === "PreToolUse") {
      this.noted.set(input.tool_use_id, input.cwd);
    }

    return {};
  };

  take(extra: unknown): string | undefined {
    const id = callId(extra);
    const folder = id === undefined ? undefined : this.noted.get(id);

    if (id !== undefined) {
      this.noted.delete(id);
    }

    return folder;
  }
}

type Look = (
  extra: unknown,
  what: (folder: string) => LookCall,
) => Promise<ReturnType<typeof answered>>;

function outlineTool(look: Look) {
  return tool(
    "outline",
    ABOUT_OUTLINE,
    {
      paths: z.array(z.string()).optional().describe("Files or folders"),
      from: from(),
    },
    (input, extra) => look(extra, (folder) => ({ kind: "outline", folder, ...input })),
    READ_ONLY,
  );
}

function readTool(look: Look) {
  return tool(
    "read",
    ABOUT_READ,
    {
      address: z
        .string()
        .describe("The address of the symbol, path#name, with both as an outline gives them"),
      from: from(),
    },
    (input, extra) => look(extra, (folder) => ({ kind: "readSymbol", folder, ...input })),
    READ_ONLY,
  );
}

function searchTool(look: Look) {
  return tool(
    "search",
    ABOUT_SEARCH,
    {
      query: z.string().describe("A name or a part of one, such as serve or Link::serve"),
      from: from(FROM_ROW),
    },
    (input, extra) => look(extra, (folder) => ({ kind: "searchSymbols", folder, ...input })),
    READ_ONLY,
  );
}

function usesTool(look: Look) {
  return tool(
    "uses",
    ABOUT_USES,
    {
      text: z.string().describe("The name or text to look for; upper and lower case count"),
      partial: z
        .boolean()
        .optional()
        .describe("true to list matches inside longer words too, after the exact ones"),
      from: from(FROM_ROW),
    },
    (input, extra) => look(extra, (folder) => ({ kind: "symbolUses", folder, ...input })),
    READ_ONLY,
  );
}

function serverFor(ask: Ask, session: string, folders: Folders) {
  const look: Look = async (extra, what) => {
    const folder = folders.take(extra);

    if (folder === undefined) {
      return answered(NO_FOLDER);
    }

    return answered(await askSymbols(ask, session, what(folder)));
  };

  return createSdkMcpServer({
    name: SERVER,
    alwaysLoad: true,
    tools: [outlineTool(look), readTool(look), searchTool(look), usesTool(look)],
  });
}

export function symbolTools(ask: Ask, session: string) {
  const folders = new Folders();
  const beforeTool: HookCallbackMatcher = { matcher: `${PREFIX}.*`, hooks: [folders.note] };

  return {
    servers: { [SERVER]: serverFor(ask, session, folders) },
    hooks: { PreToolUse: [beforeTool] },
  };
}
