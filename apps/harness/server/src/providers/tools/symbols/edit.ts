import { z } from "zod";

import type { Called } from "../../../protocol";
import type { SymbolChange } from "../../../symbols";
import { type Origin, type ToolServer, calledAnswer, changing } from "../shared";

export const EDIT_SERVER = "harness_edit";
export const EDIT = "edit";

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

type Edit = (changes: SymbolChange[], origin: Origin) => Promise<Called>;

export function symbolEdit(run: Edit): ToolServer {
  const edit = changing({
    name: EDIT,
    about: ABOUT_EDIT,
    input: INPUT,
    call: async ({ changes }, origin) => calledAnswer(await run(changes, origin)),
  });

  return { name: EDIT_SERVER, tools: [edit] };
}
