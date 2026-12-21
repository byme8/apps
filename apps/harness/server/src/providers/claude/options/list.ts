import type { SessionOption } from "../../../protocol";
import { offeredModes } from "./modes";
import { DEFAULT, type OptionsState, currentModel } from "./state";

function capitalised(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}

function modelOption(state: OptionsState): SessionOption {
  const values = state.models.map(({ value, displayName, description }) => {
    return { value, name: displayName, description };
  });

  return {
    id: "model",
    name: "Model",
    value: currentModel(state)?.value ?? state.inForce.applied?.model ?? DEFAULT,
    groups: [{ values }],
  };
}

function effortOption(state: OptionsState): SessionOption | undefined {
  const model = currentModel(state);
  const levels = model?.supportedEffortLevels ?? [];

  if (!model?.supportsEffort || levels.length === 0) {
    return undefined;
  }

  const applied = state.inForce.applied?.effort ?? DEFAULT;
  const values = [DEFAULT, ...levels].map((value) => ({ value, name: capitalised(value) }));

  return {
    id: "effort",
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
    id: "fast",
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
    id: "mode",
    name: "Mode",
    description: "What it may do without asking",
    value: state.mode,
    groups: [{ values: offeredModes(state) }],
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
