import type { ModelInfo, PermissionMode } from "@anthropic-ai/claude-agent-sdk";

import type { Mode } from "../../../protocol";
import { nextStricter } from "../../levels";
import { type OptionsState, currentModel } from "./state";

type ClaudeMode = Mode & { value: PermissionMode; description: string };

const MODES: ClaudeMode[] = [
  {
    value: "default",
    name: "Manual",
    description: "Asks before it changes or runs anything",
    level: "asks",
  },
  {
    value: "acceptEdits",
    name: "Accept edits",
    description: "Edits files without asking",
    level: "edits",
  },
  {
    value: "plan",
    name: "Plan",
    description: "Makes a plan first and changes nothing",
    level: "plan",
  },
  {
    value: "auto",
    name: "Auto",
    description: "Claude decides what needs your permission",
    level: "reviewed",
    isLimited: true,
  },
  {
    value: "bypassPermissions",
    name: "Bypass permissions",
    description: "Never asks",
    level: "free",
    neverAsks: true,
  },
  {
    value: "dontAsk",
    name: "Don't ask",
    description: "Refuses whatever is not already allowed",
    level: "asks",
  },
];

export const mayOfferBypass = process.getuid?.() !== 0;

export function knownModes(): Mode[] {
  return MODES.filter(
    ({ value }) => value !== "dontAsk" && (value !== "bypassPermissions" || mayOfferBypass),
  );
}

export function hasAuto(model: ModelInfo | undefined, state: OptionsState): boolean {
  const settings = state.inForce.effective;

  const isDisabled =
    settings?.disableAutoMode === "disable" || settings?.permissions?.disableAutoMode === "disable";

  return model?.supportsAutoMode === true && !isDisabled;
}

export function offersAuto(state: OptionsState): boolean {
  return hasAuto(currentModel(state), state);
}

export function withoutAuto(state: OptionsState): PermissionMode {
  const offered = offeredModes(state).filter(({ value }) => value !== "auto");

  return nextStricter(offered, "reviewed")?.value ?? "default";
}

export function offeredModes(state: OptionsState): ClaudeMode[] {
  const settings = state.inForce.effective;
  const bypassIsDisabled = settings?.permissions?.disableBypassPermissionsMode === "disable";

  const offered: Record<PermissionMode, boolean> = {
    default: true,
    acceptEdits: true,
    plan: true,
    auto: offersAuto(state),
    bypassPermissions: mayOfferBypass && !bypassIsDisabled,
    dontAsk: false,
  };

  return MODES.filter(({ value }) => offered[value] || value === state.mode);
}
