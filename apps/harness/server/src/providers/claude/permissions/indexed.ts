import { resolve } from "node:path";

import type {
  HookCallback,
  HookCallbackMatcher,
  HookJSONOutput,
  PreToolUseHookInput,
} from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import { sourcesOf } from "../../../workers/files/sources";
import { fieldsOf, text } from "../fields";

const SEARCHES = "Grep";
const LONGEST_S = 100;

const NO_SEARCH =
  "Grep is not available here. For source code use search, which finds symbols by name, and " +
  "uses, which finds a text inside them. For other files use find in a script for run_worker.";

const NO_PATH = "Nothing was done: the call names no file.";

const UNCHECKED =
  "Nothing was done: Harness could not check whether this is an indexed source file.";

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
  const source = `${address} is an indexed source file, and ${tool} is closed to those.`;

  if (tool === "Read") {
    return (
      `${source} Use outline with the path ${address} to see its symbols, then read with the ` +
      `address ${address}#<name> for each one you need.`
    );
  }

  return (
    `${source} Use edit with the address and mark that read gives for ${address}#<name>. It ` +
    "changes, inserts and deletes symbols."
  );
}

function elsewhere(tool: string, path: string): string {
  return (
    `${path} is an indexed source file of the folder this session works in, and ${tool} is ` +
    "closed to those. You work in a folder of your own: use the copy there, with outline, " +
    "read and edit and with paths from its root."
  );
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

  const indexedFrom = async (folder: string, given: string) => {
    const found = await sourcesOf(ask, folder, id).indexed([given]);

    return found.find(({ inside }) => inside === 0);
  };

  const own = await indexedFrom(cwd, path);

  if (own) {
    return refused(instead(tool, own.address));
  }

  const isAway = resolve(cwd) !== resolve(session);

  if (isAway && (await indexedFrom(session, resolve(cwd, path)))) {
    return refused(elsewhere(tool, path));
  }

  return {};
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

      return refused(error instanceof Error ? error.message : UNCHECKED);
    }
  };

  return {
    matcher: "Read|Edit|NotebookEdit|Write|Grep",
    hooks: [hook],
    timeout: LONGEST_S,
    onFailure: "block",
  };
}
