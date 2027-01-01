import type {
  HookCallback,
  HookCallbackMatcher,
  HookJSONOutput,
  PreToolUseHookInput,
} from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import type { SymbolChange } from "../../../symbols";
import { EDIT_TOOL, type SymbolEdits } from "../tools/symbol-edits";
import { changesIn } from "../../tools/symbols/edit";
import { UNCHECKED_EDIT, checkedEdit } from "../../permissions/edit-check";
import { NOT_IN_PLAN } from "../../permissions/edit-decision";
import { onlyLooks } from "./looking-only";

type Given = { ask: Ask; edits: SymbolEdits; folder: string };
type Permission = "allow" | "ask" | "deny";

const LONGEST_S = 100;

const ONLY_LOOKS =
  "Nothing was written: an agent of this type only looks and changes no files. Report what " +
  "should be changed.";

const UNREADABLE = "Nothing was written: the changes do not have the form that edit takes.";

function permission(decision: Permission, reason?: string): HookJSONOutput {
  return {
    hookSpecificOutput: {
      hookEventName: "PreToolUse",
      permissionDecision: decision,
      ...(reason === undefined ? {} : { permissionDecisionReason: reason }),
    },
  };
}

async function checkChanges(
  { ask, edits, folder }: Given,
  { cwd, tool_use_id, permission_mode: mode }: PreToolUseHookInput,
  changes: SymbolChange[],
): Promise<HookJSONOutput> {
  const checked = await checkedEdit({ ask, session: folder, folder: cwd, mode }, changes);

  if (checked.answer === "deny") {
    return permission("deny", checked.reason);
  }

  const { answer, files, offersAlways } = checked;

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

      return permission("deny", UNCHECKED_EDIT);
    }
  };

  return { matcher: `^${EDIT_TOOL}$`, hooks: [hook], timeout: LONGEST_S, onFailure: "block" };
}
