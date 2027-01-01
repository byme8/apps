import { z } from "zod";

import type { Ask, LookUp } from "../../protocol";
import { type Answer, type ToolServer, answerOf, readOnly } from "./shared";

export const LOOK_UP_SERVER = "harness_conversation";
export const SEARCH = "search_conversation";
export const READ = "read_conversation";

const ABOUT_SEARCH =
  "Search the earlier entries of this conversation, as the app the user works in keeps them. " +
  "An entry matches when it holds every word; case is ignored. The newest matches come first, " +
  "each with its position and the text around it.";

const ABOUT_READ =
  "Read whole entries of this conversation, tool input and output included, " +
  "from a position on.";

const FROM = "Where to go on inside the first entry, as an earlier answer said";

async function answered(ask: Ask, what: LookUp): Promise<Answer> {
  try {
    return answerOf(await ask.lookUp(what));
  } catch (error) {
    const text = error instanceof Error ? error.message : "The conversation could not be read.";

    return { ...answerOf(text), isError: true };
  }
}

export function lookUpTools(ask: Ask): ToolServer {
  const search = readOnly({
    name: SEARCH,
    about: ABOUT_SEARCH,
    input: { words: z.string().describe("Words that all occur in the entry") },
    call: ({ words }) => answered(ask, { kind: "search", words }),
  });

  const read = readOnly({
    name: READ,
    about: ABOUT_READ,
    input: {
      position: z.number().int().min(0).describe("The position of the first entry to read"),
      count: z.number().int().min(1).describe("How many entries to read"),
      from: z.number().int().min(0).optional().describe(FROM),
    },
    call: ({ position, count, from }) => {
      const rest = from === undefined ? {} : { from };

      return answered(ask, { kind: "read", position, count, ...rest });
    },
  });

  return { name: LOOK_UP_SERVER, tools: [search, read] };
}

export function searchTitle({ words }: Record<string, unknown>): string {
  return `Search the conversation for \u201C${typeof words === "string" ? words : ""}\u201D`;
}

export function readTitle({ position }: Record<string, unknown>): string {
  return `Read the conversation from entry ${String(position ?? "")}`.trimEnd();
}
