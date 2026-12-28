import { isObject } from "../../../calls";
import { RequestError } from "../../../protocol";
import type { Act } from "./act";

const PAGE_FILE = /^[a-z0-9-]+$/;

type Check = (value: unknown) => boolean;

const text: Check = (value) => typeof value === "string";
const pageFile: Check = (value) => typeof value === "string" && PAGE_FILE.test(value);
const flag: Check = (value) => typeof value === "boolean";

function optional(check: Check): Check {
  return (value) => value === undefined || check(value);
}

function list(check: Check): Check {
  return (value) => Array.isArray(value) && value.every(check);
}

function oneOf(...words: string[]): Check {
  return (value) => typeof value === "string" && words.includes(value);
}

function fields(shape: Record<string, Check>): Check {
  return (value) => {
    return isObject(value) && Object.entries(shape).every(([name, check]) => check(value[name]));
  };
}

const plainContent = fields({ kind: oneOf("text", "other"), value: text });
const diffValue = fields({ path: text, old: optional(text), new: text });
const diffContent = fields({ kind: oneOf("diff"), value: diffValue });
const content = list((value) => plainContent(value) || diffContent(value));

const kind = oneOf(
  "read",
  "edit",
  "delete",
  "move",
  "search",
  "execute",
  "think",
  "fetch",
  "switchMode",
  "question",
  "other",
);

const tool = fields({
  title: text,
  kind,
  path: optional(text),
  input: optional(list(fields({ kind: oneOf("command", "fields"), value: text }))),
  before: content,
  after: content,
});

const choice = fields({ label: text, description: text, preview: optional(text) });
const question = fields({ header: text, text, multiple: flag, choices: list(choice) });
const progress = oneOf("pending", "inProgress", "completed");
const reason = oneOf("endTurn", "maxTokens", "maxTurnRequests", "refusal", "cancelled", "unknown");

const failure = fields({
  kind: oneOf("signIn", "agent", "folder"),
  message: text,
  detail: text,
  sessionEnded: flag,
});

const use = {
  id: optional(text),
  tool,
  finish: oneOf("completed", "failed", "later"),
};

const CHECKS: Record<Act["do"], Check> = {
  say: fields({ text }),
  think: fields({ text }),
  tool: fields(use),
  ask: fields(use),
  toolDone: fields({ id: text, outcome: oneOf("completed", "failed"), output: text }),
  question: fields({ id: optional(text), questions: list(question) }),
  plan: fields({ steps: list(fields({ text, progress })) }),
  withdraw: fields({ id: text }),
  await: fields({ id: text }),
  end: fields({ reason }),
  fail: fields({ failure }),
  exit: fields({}),
  page: fields({ title: text, html: text, file: optional(pageFile) }),
  changeFile: fields({ file: pageFile, html: text }),
};

function isAct(value: unknown): value is Act {
  if (!isObject(value) || typeof value.do !== "string") {
    return false;
  }

  return Object.hasOwn(CHECKS, value.do) && CHECKS[value.do as Act["do"]](value);
}

export function readAct(value: unknown): Act {
  if (!isAct(value)) {
    throw new RequestError("badRequest", "The agent cannot do this, or a part of it is missing.");
  }

  return value;
}
