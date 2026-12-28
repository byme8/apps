import type {
  AgentInfo,
  ModelInfo,
  PermissionMode,
  Query,
  SDKControlInitializeResponse,
  Settings,
} from "@anthropic-ai/claude-agent-sdk";

type Applied = {
  model?: string;
  effort?: string | null;
  ultracodeAvailable?: boolean;
  ultracodeRequested?: boolean;
};

export type InForce = { effective?: Settings & { agent?: string }; applied?: Applied };
export type FlagSettings = Parameters<Query["applyFlagSettings"]>[0];
export type SettingsQuery = Query & { getSettings?: () => Promise<InForce | undefined> };
export type Started = SDKControlInitializeResponse & { current_permission_mode?: PermissionMode };

export type OptionsState = {
  readonly models: ModelInfo[];
  readonly agents: AgentInfo[];
  inForce: InForce;
  chosenModel: string | undefined;
  choseDefaultEffort: boolean;
  mode: PermissionMode;
  fast: boolean;
};

export const DEFAULT = "default";

const BUILT_IN_AGENTS = new Set([
  "claude",
  "claude-code-guide",
  "Explore",
  "general-purpose",
  "Plan",
  "statusline-setup",
  "web-fetch",
]);

export function stateAtStart(started: Started): OptionsState {
  return {
    models: started.models,
    agents: started.agents.filter(({ name }) => !BUILT_IN_AGENTS.has(name)),
    inForce: {},
    chosenModel: undefined,
    choseDefaultEffort: false,
    mode: started.current_permission_mode ?? "default",
    fast: (started.fast_mode_state ?? "off") !== "off",
  };
}

export function currentModel(state: OptionsState): ModelInfo | undefined {
  const { models, inForce, chosenModel } = state;
  const wanted = chosenModel ?? inForce.effective?.model ?? DEFAULT;
  const running = inForce.applied?.model;
  const named = models.find(({ value }) => value === wanted);
  const namedRuns = !running || !named?.resolvedModel || named.resolvedModel === running;

  if (named && namedRuns) {
    return named;
  }

  return models.find(({ resolvedModel }) => resolvedModel === running) ?? named;
}
