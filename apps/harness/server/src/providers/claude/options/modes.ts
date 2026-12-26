import type { PermissionMode } from "@anthropic-ai/claude-agent-sdk";

import type { Mode } from "../../../protocol";
import { type OptionsState, currentModel } from "./state";

type ClaudeMode = Mode & { value: PermissionMode; description: string };

const MODES: ClaudeMode[] = [
  { value: "default", name: "Manual", description: "Asks before it changes or runs anything" },
  { value: "acceptEdits", name: "Accept edits", description: "Edits files without asking" },
  { value: "plan", name: "Plan", description: "Makes a plan first and changes nothing" },
  {
    value: "auto",
    name: "Auto",
    description: "Claude decides what needs your permission",
    isLimited: true,
  },
  {
    value: "bypassPermissions",
    name: "Bypass permissions",
    description: "Never asks",
    neverAsks: true,
  },
  { value: "dontAsk", name: "Don't ask", description: "Refuses whatever is not already allowed" },
];

export const mayOfferBypass = process.getuid?.() !== 0;

export function knownModes(): Mode[] {
  return MODES.filter(
    ({ value }) => value !== "dontAsk" && (value !== "bypassPermissions" || mayOfferBypass),
  );
}

export function offersAuto(state: OptionsState): boolean {
  const settings = state.inForce.effective;

  const isDisabled =
    settings?.disableAutoMode === "disable" || settings?.permissions?.disableAutoMode === "disable";

  return currentModel(state)?.supportsAutoMode === true && !isDisabled;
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
