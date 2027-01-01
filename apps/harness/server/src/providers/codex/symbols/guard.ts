import { randomUUID } from "node:crypto";

import { z } from "zod";

import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import { UNCHECKED_FILE, indexedAmong, useCopy, useEdit } from "../../permissions/indexed-files";
import {
  type Answer,
  type Origin,
  type SharedTool,
  type ToolServer,
  answerOf,
  readOnly,
} from "../../tools/shared";
import { patchedPaths } from "./patches";
import type { Caller, CallerOf } from "./caller";
import { attemptLook } from "../tools/attempts";
import { PROGRAM_REFUSED } from "./programs";

export const GUARD_SERVER = "harness_guard";
export const CHECK_PATCH = "check_patch";
export const CHECK_PROGRAM = "check_program";

const PATCH = "apply_patch";
const ABOUT = "Harness calls this before a tool runs.";
const NO_PATH = "Nothing was done: the patch names no file that Harness can read.";

const NO_SHELL =
  "There is no shell here. Run commands as a worker with run_worker, and look at and change " +
  "source files with outline, read, search, uses and edit.";

function refused(reason: string): Answer {
  const hookSpecificOutput = {
    hookEventName: "PreToolUse",
    permissionDecision: "deny",
    permissionDecisionReason: reason,
  };

  return answerOf(JSON.stringify({ hookSpecificOutput }));
}

function refusedIn(caller: Caller | undefined, attempt: Attempt, reason: string): Answer {
  caller?.rows.show({
    id: `refused-${randomUUID()}`,
    ...attemptLook(attempt),
    status: "failed",
    content: [{ kind: "text", value: reason }],
  });

  return refused(reason);
}

type Patch = { patch: string; folder: string; tool: string };
type Place = { ask: Ask; session: string; callerOf: CallerOf };
type Attempt = { tool: string; given: unknown; folder: string };

async function problemOf({ ask, session }: Place, given: Patch): Promise<string | undefined> {
  const { patch, folder, tool } = given;

  if (tool !== PATCH) {
    return NO_SHELL;
  }

  const paths = patchedPaths(patch);

  if (paths.length === 0 || !folder) {
    return NO_PATH;
  }

  const hit = await indexedAmong({ ask, session, folder, id: PATCH }, paths);

  if (!hit) {
    return undefined;
  }

  return hit.isAway ? useCopy(PATCH, hit.path) : useEdit(PATCH, hit.address);
}

export function guardServer(place: Place): ToolServer {
  const checkPatch = readOnly({
    name: CHECK_PATCH,
    about: ABOUT,
    input: { patch: z.string(), folder: z.string(), tool: z.string() },
    call: async (given, { agent }: Origin) => {
      const { tool, folder, patch } = given;

      const deny = (reason: string) =>
        refusedIn(place.callerOf(agent), { tool, folder, given: patch }, reason);

      try {
        const problem = await problemOf(place, given);

        return problem === undefined ? answerOf("{}") : deny(problem);
      } catch (error) {
        logError("codex: the check of a patch", error);

        return deny(error instanceof Error ? error.message : UNCHECKED_FILE);
      }
    },
  });

  const checkProgram = readOnly({
    name: CHECK_PROGRAM,
    about: ABOUT,
    input: { tool: z.string(), folder: z.string(), given: z.unknown() },
    call: async (attempt, { agent }: Origin) =>
      refusedIn(place.callerOf(agent), attempt, PROGRAM_REFUSED),
  });

  const tools: SharedTool[] = [checkPatch, checkProgram];

  return { name: GUARD_SERVER, tools: tools.map((tool) => ({ ...tool, isHidden: true })) };
}
