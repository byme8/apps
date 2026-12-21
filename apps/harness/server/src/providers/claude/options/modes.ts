import type { PermissionMode } from "@anthropic-ai/claude-agent-sdk";

import { type OptionsState, currentModel } from "./state";

type Mode = { value: PermissionMode; name: string; description: string };

const MODES: Mode[] = [
  { value: "default", name: "Manual", description: "Asks before it changes or runs anything" },
  { value: "acceptEdits", name: "Accept edits", description: "Edits files without asking" },
  { value: "plan", name: "Plan", description: "Makes a plan first and changes nothing" },
  { value: "auto", name: "Auto", description: "Claude decides what needs your permission" },
  { value: "bypassPermissions", name: "Bypass permissions", description: "Never asks" },
  { value: "dontAsk", name: "Don't ask", description: "Refuses whatever is not already allowed" },
];

export const mayOfferBypass = process.getuid?.() !== 0;

export function offeredModes(state: OptionsState): Mode[] {
  const settings = state.inForce.effective;
  const autoIsDisabled = settings?.disableAutoMode === "disable";
  const bypassIsDisabled = settings?.permissions?.disableBypassPermissionsMode === "disable";

  const offered: Record<PermissionMode, boolean> = {
    default: true,
    acceptEdits: true,
    plan: true,
    auto: currentModel(state)?.supportsAutoMode === true && !autoIsDisabled,
    bypassPermissions: mayOfferBypass && !bypassIsDisabled,
    dontAsk: false,
  };

  return MODES.filter(({ value }) => offered[value] || value === state.mode);
}
