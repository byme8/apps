import { createSdkMcpServer, tool } from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";

import type { Ask, Called } from "../../../../protocol";
import type { SymbolChange } from "../../../../symbols";
import { callId } from "../symbols";
import type { SymbolEdits } from "./edits";

const SERVER = "harness_edit";

export const EDIT_TOOL = `mcp__${SERVER}__edit`;

const NOT_PLANNED: Called = {
  text: "Nothing was written: this is not the edit that Harness has checked. Call edit again.",
  failed: true,
};

const ABOUT_EDIT =
  "Change source code by symbol, with one or more changes, also in several files. Either all " +
  "of them are written or none. Replace, change and delete need the address with its mark, " +
  "path#Name@mark, as read or an earlier edit gave it; if the symbol has changed since, " +
  "nothing is written and the answer holds its present text and mark. The imports of a file " +
  "are the symbol imports. A type, impl or class with members cannot be replaced as a whole: " +
  "change a text inside it or edit its members. The answer gives the new marks, so you need " +
  "not read again. Nothing is compiled; if the new file does not parse, it is written all the " +
  "same and the answer names the line.";

const marked = z.string().describe("path#Name@mark");
const code = z.string().describe("Source code with its indentation");

const CHANGE = z.discriminatedUnion("kind", [
  z
    .object({ kind: z.literal("replace"), address: marked, text: code })
    .describe("Replace a symbol"),
  z
    .object({
      kind: z.literal("change"),
      address: marked,
      old: z.string().describe("A text that occurs exactly once in the symbol"),
      new: z.string().describe("The text to put in its place"),
    })
    .describe("Change a text inside a symbol"),
  z.object({ kind: z.literal("delete"), address: marked }).describe("Delete a symbol"),
  z
    .object({
      kind: z.literal("insert"),
      address: z.string().describe("path#Name, with or without a mark"),
      place: z.enum(["before", "after"]),
      text: code,
    })
    .describe("Put code before or after a symbol"),
  z
    .object({ kind: z.literal("create"), path: z.string(), text: code })
    .describe("Create a source file that does not exist yet"),
]);

const INPUT = { changes: z.array(CHANGE).min(1) };

export function changesIn(input: unknown): SymbolChange[] | undefined {
  return z.object(INPUT).safeParse(input).data?.changes;
}

export function symbolEditServers(ask: Ask, edits: SymbolEdits) {
  const run = async (changes: SymbolChange[], id: string | undefined): Promise<Called> => {
    const edit = id === undefined ? undefined : edits.start(id, changes);

    if (id === undefined || !edit) {
      return NOT_PLANNED;
    }

    const { folder, files } = edit;
    const approved = files.map(({ path }) => path);
    const answer = await ask.call({ kind: "editSymbols", folder, changes: edit.changes, approved });

    edits.wrote(id, answer.files ?? []);

    return answer;
  };

  const edit = tool("edit", ABOUT_EDIT, INPUT, async ({ changes }, extra) => {
    const { text, failed } = await run(changes, callId(extra));

    return { content: [{ type: "text" as const, text }], isError: failed };
  });

  return { [SERVER]: createSdkMcpServer({ name: SERVER, alwaysLoad: true, tools: [edit] }) };
}
