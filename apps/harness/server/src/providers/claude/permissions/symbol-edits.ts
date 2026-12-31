import { resolve } from "node:path";

import type {
  HookCallback,
  HookCallbackMatcher,
  HookJSONOutput,
  PreToolUseHookInput,
} from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import { type SymbolChange, changedPaths } from "../../../symbols";
import type { SymbolEdits } from "../tools/symbol-edit/edits";
import { EDIT_TOOL, changesIn } from "../tools/symbol-edit/tool";
import { NOT_IN_PLAN, decided } from "./edit-decision";
import { EditRules } from "./edit-rules";
import { droppedFile } from "./file-rules";
import { onlyLooks } from "./looking-only";
import { spelled } from "./places";
import { pathsIn } from "./unread";

type Given = { ask: Ask; edits: SymbolEdits; folder: string };
type Permission = "allow" | "ask" | "deny";

const LONGEST_S = 100;

const ONLY_LOOKS =
  "Nothing was written: an agent of this type only looks and changes no files. Report what " +
  "should be changed.";

const UNREAD =
  "Nothing was written: the user's permission rules forbid reading this file. Do not try " +
  "another way.";

const UNREADABLE = "Nothing was written: the changes do not have the form that edit takes.";
const UNCHECKED = "Nothing was written: Harness could not check the permission for this edit.";

function permission(decision: Permission, reason?: string): HookJSONOutput {
  return {
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: decision,
      ...(reason === undefined ? {} : { permissionDecisionReason: reason }),
    },
  };
}

function namesUnread(rules: EditRules, cwd: string, changes: SymbolChange[]): boolean {
  const isUnread = rules.readDenials();

  if (!isUnread) {
    return false;
  }

  const paths = pathsIn(changes).flatMap((path) => spelled(cwd, path));

  return paths.some(isUnread);
}

async function checkChanges(
  { ask, edits, folder }: Given,
  { cwd, tool_use_id, permission_mode: mode }: PreToolUseHookInput,
  changes: SymbolChange[],
): Promise<HookJSONOutput> {
  const rules = await EditRules.read({ folder, cwd });
  const problem = droppedFile(rules, folder);

  if (problem !== undefined) {
    return permission("deny", `Nothing was written: ${problem}`);
  }

  if (namesUnread(rules, cwd, changes)) {
    return permission("deny", UNREAD);
  }

  const plan = await ask.call({ kind: "planEdit", folder: cwd, changes });
  const { files = [] } = plan;

  if (plan.failed || files.length === 0) {
    return permission("deny", plan.text || UNCHECKED);
  }

  const named = changedPaths(changes).map((path) => resolve(cwd, path));
  const { answer, reason, offersAlways = false } = decided({ mode, named, files, rules });

  if (answer === "deny") {
    return permission("deny", reason);
  }

  edits.plan(tool_use_id, { folder: cwd, changes, files, offersAlways });

  return answer === "pass" ? {} : permission(answer);
}

async function check(given: Given, input: PreToolUseHookInput): Promise<HookJSONOutput> {
  const { cwd, tool_input, agent_type = "", permission_mode: mode } = input;

  if (await onlyLooks(agent_type, cwd)) {
    return permission("deny", ONLY_LOOKS);
  }

  if (mode === "plan") {
    return permission("deny", NOT_IN_PLAN);
  }

  const changes = changesIn(tool_input);

  if (!changes) {
    return permission("deny", UNREADABLE);
  }

  return checkChanges(given, input, changes);
}

export function beforeSymbolEdit(given: Given): HookCallbackMatcher {
  const hook: HookCallback = async (input) => {
    if (input.hook_event_name !== "PreToolUse") {
      return {};
    }

    try {
      return await check(given, input);
    } catch (error) {
      logError("the check of a symbol edit", error);

      return permission("deny", UNCHECKED);
    }
  };

  return { matcher: `^${EDIT_TOOL}$`, hooks: [hook], timeout: LONGEST_S, onFailure: "block" };
}
