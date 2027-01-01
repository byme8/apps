export type Tell = (method: string, params: object) => void;
export type Answer = (params: Record<string, unknown>, tell: Tell) => unknown;

export const CODEX_THREAD = "codex-thread";

const EFFORTS = ["low", "medium", "high"].map((reasoningEffort) => ({ reasoningEffort }));

export function model(name: string, more: object = {}): object {
  return {
    model: name,
    displayName: name.toUpperCase(),
    description: `The model ${name}`,
    supportedReasoningEfforts: EFFORTS,
    defaultReasoningEffort: "medium",
    serviceTiers: [],
    ...more,
  };
}

export const MODELS = [
  model("large", { serviceTiers: [{ id: "priority" }], isDefault: true }),
  model("small"),
];

export function opened(more: object = {}): object {
  return {
    thread: { id: CODEX_THREAD },
    model: "large",
    reasoningEffort: "medium",
    approvalPolicy: "on-request",
    approvalsReviewer: "user",
    sandbox: { type: "readOnly" },
    ...more,
  };
}

export const USUAL: Record<string, Answer> = {
  initialize: () => ({}),
  "account/read": () => ({ account: { type: "chatgpt" }, requiresOpenaiAuth: true }),
  "config/read": () => ({ config: {} }),
  "model/list": () => ({ data: MODELS }),
  "configRequirements/read": () => ({ requirements: null }),
  "thread/start": ({ ephemeral }) => {
    if (ephemeral) {
      throw new Error("The stand-in has no small model.");
    }

    return opened();
  },
  "thread/resume": () => opened(),
  "thread/turns/list": () => ({ data: [] }),
  "skills/list": () => ({ data: [] }),
  "turn/steer": () => ({}),
  "turn/settings/update": () => ({ status: "applied" }),
};
