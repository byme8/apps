import type {
  HookCallback,
  HookCallbackMatcher,
  HookJSONOutput,
  PreToolUseHookInput,
} from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import { UNCHECKED_FILE, indexedAmong, useCopy, useEdit } from "../../permissions/indexed-files";
import { fieldsOf, text } from "../fields";

const SEARCHES = "Grep";
const LONGEST_S = 100;

const NO_SEARCH =
  "Grep is not available here. For source code use search, which finds symbols by name, and " +
  "uses, which finds a text inside them. For other files use find in a script for run_worker.";

const NO_PATH = "Nothing was done: the call names no file.";

function refused(reason: string): HookJSONOutput {
  return {
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: "deny",
      permissionDecisionReason: reason,
    },
  };
}

function instead(tool: string, address: string): string {
  if (tool === "Read") {
    return (
      `${address} is an indexed source file, and Read is closed to those. Use outline with the ` +
      `path ${address} to see its symbols, then read with the address ${address}#<name> for ` +
      "each one you need."
    );
  }

  return useEdit(tool, address);
}

async function check(
  ask: Ask,
  session: string,
  { cwd, tool_name: tool, tool_input, tool_use_id: id }: PreToolUseHookInput,
): Promise<HookJSONOutput> {
  if (tool === SEARCHES) {
    return refused(NO_SEARCH);
  }

  const { file_path, notebook_path } = fieldsOf(tool_input);
  const path = text(file_path) ?? text(notebook_path);

  if (path === undefined) {
    return refused(NO_PATH);
  }

  const hit = await indexedAmong({ ask, session, folder: cwd, id }, [path]);

  if (!hit) {
    return {};
  }

  return refused(hit.isAway ? useCopy(tool, path) : instead(tool, hit.address));
}

export function beforeFileTool(ask: Ask, session: string): HookCallbackMatcher {
  const hook: HookCallback = async (input) => {
    if (input.hook_event_name !== "PreToolUse") {
      return {};
    }

    try {
      return await check(ask, session, input);
    } catch (error) {
      logError("the check of a file tool", error);

      return refused(error instanceof Error ? error.message : UNCHECKED_FILE);
    }
  };

  return {
    matcher: "Read|Edit|NotebookEdit|Write|Grep",
    hooks: [hook],
    timeout: LONGEST_S,
    onFailure: "block",
  };
}
