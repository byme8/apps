import type { Ask, HarnessCall } from "../../protocol";
import { Refused } from "../laws/shell";
import type { Changes, Indexed, Sources } from "../types";

const NOTHING: Changes = { files: [], leftOut: 0 };

const problem = (reason: string): Changes => ({ ...NOTHING, problem: reason });

const UNSURE =
  "[RULE-indexed-file] Harness cannot say whether this is an indexed source file, " +
  "so it was not touched";

async function answered(ask: Ask, what: HarnessCall): Promise<string> {
  const { text, failed } = await ask.call(what);

  if (failed) {
    throw new Error(text);
  }

  return text;
}

export function sourcesOf(ask: Ask, folder: string, run: string): Sources {
  const answer = (what: HarnessCall) => answered(ask, what);
  let missing: string | undefined;

  async function compared(): Promise<Changes> {
    if (missing !== undefined) {
      return problem(missing);
    }

    try {
      return JSON.parse(await answer({ kind: "compareSources", run })) as Changes;
    } catch (error) {
      return problem((error as Error).message);
    }
  }

  return {
    async indexed(paths) {
      try {
        return JSON.parse(await answer({ kind: "indexedFiles", folder, paths })) as Indexed[];
      } catch (error) {
        const { message } = error as Error;

        throw new Refused(`${UNSURE}: ${message}`);
      }
    },

    async keep() {
      try {
        await answer({ kind: "keepSources", folder, run });
      } catch (error) {
        missing = (error as Error).message;
      }
    },

    compare: compared,
  };
}
