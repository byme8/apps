import type { HookCallback, HookCallbackMatcher } from "@anthropic-ai/claude-agent-sdk";

import type { RunSettings } from "../../../workers/types";
import { RUN_OUTPUT as OUTPUT } from "../../tools/workers/run-output";
import { type InSession, Workers, scriptProblem } from "../../tools/workers/runs";
import { RUN_WORKER as RUN, WORKER_SERVER, workerServer } from "../../tools/workers/tools";
import { fieldsOf, text } from "../fields";
import { nameIn, serversOf } from "./harness-tools";
import { Folders } from "./symbols";

export const RUN_WORKER = nameIn(WORKER_SERVER, RUN);
export const RUN_OUTPUT = nameIn(WORKER_SERVER, OUTPUT);

export const NO_SHELL = [
  "Bash",
  "PowerShell",
  "Monitor",
  "mcp__plugin_a_worker",
  "mcp__*__execute_terminal_command",
];

export function workerTools(folder: string, runs: RunSettings, session: InSession) {
  const workers = new Workers(folder, runs, session);
  const folders = new Folders();

  const check: HookCallback = async (input, id, options) => {
    if (input.hook_event_name !== "PreToolUse") {
      return {};
    }

    const problem = await scriptProblem(text(fieldsOf(input.tool_input).script) ?? "");

    if (problem !== undefined) {
      return {
        hookSpecificOutput: {
          hookEventName: "PreToolUse",
          permissionDecision: "deny",
          permissionDecisionReason: problem,
        },
      };
    }

    return folders.note(input, id, options);
  };

  const beforeTool: HookCallbackMatcher = { matcher: RUN_WORKER, hooks: [check] };

  return {
    servers: serversOf(workerServer(workers), folders.originOf),
    hooks: [beforeTool],
    stop: () => workers.stop(),
  };
}
