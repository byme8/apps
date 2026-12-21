import { type Answer, type OptionValue, RequestError } from "./protocol";

export type ManualCall =
  | { method: "scenarios"; params: object }
  | { method: "act"; params: { thread: number; act: Record<string, unknown>; speed: string } }
  | {
      method: "play";
      params: { thread: number; scenario: string; speed: string; hold?: number };
    }
  | { method: "playback"; params: { thread: number; control: string } }
  | { method: "saveScenario"; params: { thread: number; name: string; about: string } };

export type AgentCall =
  | { method: "hello"; params: { version: number } }
  | { method: "refresh" | "shutdown"; params: object }
  | { method: "create"; params: { thread: number; harness: string; folder: string } }
  | { method: "prompt"; params: { thread: number; text: string } }
  | { method: "answer"; params: { thread: number; request: number; choice: string } }
  | { method: "reply"; params: { thread: number; request: number; answers: Answer[] | null } }
  | { method: "setOption"; params: { thread: number; option: string; value: OptionValue } }
  | { method: "interrupt" | "close"; params: { thread: number } };

export type Call = AgentCall | ManualCall;

type Frame = { id: number; body: Record<string, unknown> };
type Shape = Record<string, readonly string[]>;

const COUNT = ["count"] as const;
const TEXT = ["string"] as const;
const THREAD = { thread: COUNT };

const MANUAL: Record<ManualCall["method"], Shape> = {
  scenarios: {},
  act: { ...THREAD, act: ["object"], speed: TEXT },
  play: { ...THREAD, scenario: TEXT, speed: TEXT, hold: ["count", "undefined"] },
  playback: { ...THREAD, control: TEXT },
  saveScenario: { ...THREAD, name: TEXT, about: TEXT },
};

const SHAPES: Record<Call["method"], Shape> = {
  hello: { version: COUNT },
  refresh: {},
  shutdown: {},
  create: { ...THREAD, harness: TEXT, folder: TEXT },
  prompt: { ...THREAD, text: TEXT },
  answer: { ...THREAD, request: COUNT, choice: TEXT },
  reply: { ...THREAD, request: COUNT, answers: ["answers"] },
  setOption: { ...THREAD, option: TEXT, value: ["string", "boolean"] },
  interrupt: THREAD,
  close: THREAD,
  ...MANUAL,
};

export function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isCount(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) >= 0;
}

function isAnswer(value: unknown): value is Answer {
  if (!isObject(value) || !Array.isArray(value.labels)) {
    return false;
  }

  const { labels, other } = value;
  const isTyped = other === undefined || typeof other === "string";

  return isTyped && labels.every((label) => typeof label === "string");
}

function typeOf(value: unknown): string {
  if (isCount(value)) {
    return "count";
  }

  const isReply = value === null || (Array.isArray(value) && value.every(isAnswer));

  return isReply ? "answers" : typeof value;
}

function parseJson(source: string): unknown {
  try {
    return JSON.parse(source);
  } catch {
    return undefined;
  }
}

export function parseFrame(frame: string): Frame | undefined {
  const body = parseJson(frame);

  if (!isObject(body) || !isCount(body.id)) {
    return undefined;
  }

  return { id: body.id, body };
}

function isMethod(value: unknown): value is Call["method"] {
  return typeof value === "string" && Object.hasOwn(SHAPES, value);
}

export function isManual(call: Call): call is ManualCall {
  return Object.hasOwn(MANUAL, call.method);
}

export function parseCall({ method, params = {} }: Record<string, unknown>): Call {
  if (!isMethod(method)) {
    throw new RequestError("badRequest", "The method is not known.");
  }

  if (!isObject(params)) {
    throw new RequestError("badRequest", `The parameters of ${method} are not an object.`);
  }

  for (const [field, types] of Object.entries(SHAPES[method])) {
    if (!types.includes(typeOf(params[field]))) {
      const problem = `The field ${field} of ${method} is missing or has the wrong type.`;

      throw new RequestError("badRequest", problem);
    }
  }

  return { method, params } as Call;
}
