import type { ModelInfo } from "@anthropic-ai/claude-agent-sdk";

import { SHARED_OPTIONS, type SessionOption } from "../../../protocol";
import { capitalised } from "../../../text";
import { hasAuto, offeredModes } from "./modes";
import { DEFAULT, type OptionsState, currentModel } from "./state";

function effortsOf(model: ModelInfo | undefined): string[] {
  const levels = model?.supportedEffortLevels ?? [];

  return model?.supportsEffort && levels.length > 0 ? [DEFAULT, ...levels] : [];
}

function modelOption(state: OptionsState): SessionOption {
  const values = state.models.map((model) => {
    const { value, displayName, description } = model;

    const lacks = hasAuto(model, state) ? {} : { lacks: ["auto"] };

    return { value, name: displayName, description, efforts: effortsOf(model), ...lacks };
  });

  return {
    id: SHARED_OPTIONS.model,
    name: "Model",
    value: currentModel(state)?.value ?? state.inForce.applied?.model ?? DEFAULT,
    groups: [{ values }],
  };
}

function effortOption(state: OptionsState): SessionOption | undefined {
  const efforts = effortsOf(currentModel(state));

  if (efforts.length === 0) {
    return undefined;
  }

  const applied = state.inForce.applied?.effort ?? DEFAULT;
  const values = efforts.map((value) => ({ value, name: capitalised(value) }));

  return {
    id: SHARED_OPTIONS.effort,
    name: "Effort",
    description: "How hard the model thinks",
    value: state.choseDefaultEffort ? DEFAULT : applied,
    groups: [{ values }],
  };
}

function fastOption(state: OptionsState): SessionOption | undefined {
  if (!currentModel(state)?.supportsFastMode) {
    return undefined;
  }

  return {
    id: SHARED_OPTIONS.fast,
    name: "Fast mode",
    description: "Faster replies on the models that have it",
    value: state.fast,
    groups: [],
  };
}

function ultracodeOption({ inForce }: OptionsState): SessionOption | undefined {
  if (!inForce.applied?.ultracodeAvailable) {
    return undefined;
  }

  return {
    id: "ultracode",
    name: "Ultracode",
    description: "Dynamic workflows on every task, at any effort",
    value: inForce.applied.ultracodeRequested === true,
    groups: [],
  };
}

function modeOption(state: OptionsState): SessionOption {
  return {
    id: SHARED_OPTIONS.mode,
    name: "Mode",
    description: "What it may do without asking",
    value: state.mode,
    groups: [
      {
        values: offeredModes(state).map(({ value, name, description }) => ({
          value,
          name,
          description,
        })),
      },
    ],
  };
}

function agentOption({ agents, inForce }: OptionsState): SessionOption | undefined {
  if (agents.length === 0) {
    return undefined;
  }

  const values = agents.map(({ name, description }) => ({ value: name, name, description }));

  return {
    id: "agent",
    name: "Agent",
    description: "The agent that leads the conversation",
    value: inForce.effective?.agent ?? DEFAULT,
    groups: [{ values: [{ value: DEFAULT, name: "Default" }, ...values] }],
  };
}

export function listOptions(state: OptionsState): SessionOption[] {
  const options = [
    modelOption(state),
    effortOption(state),
    fastOption(state),
    ultracodeOption(state),
    modeOption(state),
    agentOption(state),
  ];

  return options.filter((option) => option !== undefined);
}
