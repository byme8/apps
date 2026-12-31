import { join } from "node:path";

import { tool } from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";

import type { Ask } from "../../../../protocol";
import { RUN_ID } from "../../../../workers/keeping";
import { type Asked, type Told, outputPart } from "../../../../workers/output/part";

const NAME = "run_output";
const LONGEST_WORDS = 200;

export const RUN_OUTPUT = `mcp__harness_workers__${NAME}`;

const ABOUT =
  "Read a part of what one command of a worker printed, at most 4,000 characters. The report " +
  "of run_worker names the run and its commands. Give around to see the place where a text " +
  "occurs, or from to read from a position on; without both you get the beginning. Of an " +
  "output over 5 MB the beginning and the end are kept, and all of it is deleted 14 days " +
  "after the end of the run.";

const NOT_HERE: Record<string, string> = {
  none:
    "There is no such run in this conversation. run_output reads only the runs of this " +
    "conversation; take the id from the report of run_worker.",
  asked: "This run was never started, so it has no output.",
};

async function read(
  runs: string,
  ask: Ask,
  { run, command, ...asked }: Asked & { run: string; command: number },
): Promise<Told> {
  try {
    const known = RUN_ID.test(run) ? await ask.lookUp({ kind: "run", id: run }) : "none";

    if (known === "held") {
      return outputPart(join(runs, run), command, asked);
    }

    return { text: NOT_HERE[known] ?? known, failed: true };
  } catch (error) {
    return {
      text: error instanceof Error ? error.message : "The output could not be read.",
      failed: true,
    };
  }
}

export function runOutput(runs: string, ask: Ask) {
  return tool(
    NAME,
    ABOUT,
    {
      run: z.string().describe("The id of the run, as its report gives it"),
      command: z.number().int().min(1).describe("The number of the command in that run"),
      from: z
        .number()
        .int()
        .optional()
        .describe(
          "The position to start from; below 0 it counts from the end, so -3000 is the end",
        ),
      around: z
        .string()
        .min(1)
        .max(LONGEST_WORDS)
        .optional()
        .describe("A text to look for, from the position on; case is ignored"),
    },
    async (asked) => {
      const { text, failed } = await read(runs, ask, asked);

      return { content: [{ type: "text" as const, text }], isError: failed };
    },
    { annotations: { readOnlyHint: true } },
  );
}
