import { type Answer, type Called, type OptionValue, RequestError } from "./protocol";

export type SmallPurpose = "topics" | "sorting";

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
  | { method: "limits" | "offer"; params: { harness: string } }
  | {
      method: "create";
      params: { thread: number; harness: string; folder: string; symbols?: boolean };
    }
  | {
      method: "resume";
      params: {
        thread: number;
        harness: string;
        folder: string;
        session: string;
        mark?: string;
        sent: string[];
        fork?: boolean;
        symbols?: boolean;
      };
    }
  | {
      method: "prompt" | "steer";
      params: {
        thread: number;
        message: number;
        uuid: string;
        text: string;
        images?: string[];
        context?: string;
      };
    }
  | { method: "found"; params: { thread: number; lookup: number; text: string } }
  | { method: "called"; params: Called & { thread: number; call: number } }
  | {
      method: "askSmall";
      params: {
        thread: number;
        purpose: SmallPurpose;
        harness: string;
        instructions: string;
        text: string;
        form: object;
      };
    }
  | { method: "stopSmall"; params: { thread: number; purpose: SmallPurpose } }
  | { method: "answer"; params: { thread: number; request: number; choice: string } }
  | { method: "reply"; params: { thread: number; request: number; answers: Answer[] | null } }
  | { method: "setOption"; params: { thread: number; option: string; value: OptionValue } }
  | { method: "stopTask"; params: { thread: number; task: string } }
  | { method: "interrupt" | "close"; params: { thread: number } };

export type Call = AgentCall | ManualCall;

type Frame = { id: number; body: Record<string, unknown> };
type Shape = Record<string, readonly string[]>;

const COUNT = ["count"] as const;
const TEXT = ["string"] as const;
const PURPOSE = ["purpose"] as const;
const IMAGES = ["strings", "undefined"] as const;
const THREAD = { thread: COUNT };

const SENDING = {
  ...THREAD,
  message: COUNT,
  uuid: TEXT,
  text: TEXT,
  images: IMAGES,
  context: ["string", "undefined"],
};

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
  limits: { harness: TEXT },
  offer: { harness: TEXT },
  shutdown: {},
  create: { ...THREAD, harness: TEXT, folder: TEXT, symbols: ["boolean", "undefined"] },
  resume: {
    ...THREAD,
    harness: TEXT,
    folder: TEXT,
    session: TEXT,
    mark: ["string", "undefined"],
    sent: ["strings"],
    fork: ["boolean", "undefined"],
    symbols: ["boolean", "undefined"],
  },
  prompt: SENDING,
  steer: SENDING,
  found: { ...THREAD, lookup: COUNT, text: TEXT },
  called: {
    ...THREAD,
    call: COUNT,
    text: TEXT,
    failed: ["boolean"],
    about: ["object", "undefined"],
    files: ["diffs", "undefined"],
  },
  askSmall: {
    ...THREAD,
    purpose: PURPOSE,
    harness: TEXT,
    instructions: TEXT,
    text: TEXT,
    form: ["object"],
  },
  stopSmall: { ...THREAD, purpose: PURPOSE },
  answer: { ...THREAD, request: COUNT, choice: TEXT },
  reply: { ...THREAD, request: COUNT, answers: ["answers"] },
  setOption: { ...THREAD, option: TEXT, value: ["string", "boolean"] },
  interrupt: THREAD,
  stopTask: { ...THREAD, task: TEXT },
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

function isReply(value: unknown): boolean {
  return value === null || (Array.isArray(value) && value.every(isAnswer));
}

function isStrings(value: unknown): boolean {
  return Array.isArray(value) && value.every((item) => typeof item === "string");
}

function isDiff(value: unknown): boolean {
  if (!isObject(value)) {
    return false;
  }

  const { path, old = "", new: changed } = value;

  return [path, old, changed].every((text) => typeof text === "string");
}

const FITS: Record<string, (value: unknown) => boolean> = {
  count: isCount,
  string: (value) => typeof value === "string",
  boolean: (value) => typeof value === "boolean",
  object: isObject,
  purpose: (value) => value === "topics" || value === "sorting",
  undefined: (value) => value === undefined,
  answers: isReply,
  strings: isStrings,
  diffs: (value) => Array.isArray(value) && value.every(isDiff),
};

function fits(value: unknown, types: readonly string[]): boolean {
  return types.some((type) => FITS[type]?.(value) === true);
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
    if (!fits(params[field], types)) {
      const problem = `The field ${field} of ${method} is missing or has the wrong type.`;

      throw new RequestError("badRequest", problem);
    }
  }

  return { method, params } as Call;
}
