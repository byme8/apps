import { log } from "../../log";
import { type ErrorCode, RequestError } from "../../protocol";
import { Stderr } from "../process";
import type { Question, Small } from "../provider";
import type { Link } from "./link/link";
import {
  type EndedTurn,
  type Model,
  anything,
  itemTold,
  threadOpened,
  turnCompleted,
  usageTold,
} from "./link/types";
import { readModels, usualOf } from "./options/models";
import { NO_ENDLESS_RETRIES, greet } from "./session/beginning";
import { hasStatus, isSignedOut } from "./session/turn";
import { askSilently } from "./silent";

const MODEL = "gpt-6-luna";
const ROOM = 240_000;
const NO_RESULT = "The small model ended without an answer.";
const TOO_MANY_REQUESTS = 429;

const LIMITS = new Set<unknown>([
  "usageLimitExceeded",
  "rateLimitExceeded",
  "sessionBudgetExceeded",
  "apiKeySpendLimitExceeded",
  "projectSpendLimitExceeded",
  "organizationSpendLimitExceeded",
  "gatewaySpendLimitExceeded",
]);

const REFUSALS = new Set<unknown>(["cyberPolicy", "bioPolicy", "misalignmentPolicyViolation"]);

const ALONE = {
  ephemeral: true,
  isolatedDynamicTools: true,
  dynamicTools: [],
  environments: [],
  sandbox: "read-only",
  approvalPolicy: "never",
  developerInstructions: "",
  config: NO_ENDLESS_RETRIES,
};

function codeOf(info: unknown): ErrorCode {
  if (LIMITS.has(info) || hasStatus(info, TOO_MANY_REQUESTS)) {
    return "limit";
  }

  if (REFUSALS.has(info)) {
    return "refused";
  }

  return isSignedOut(info) ? "signIn" : "agent";
}

class Hearing {
  readonly complaints = new Stderr();
  readonly ended: Promise<EndedTurn>;
  private said = "";
  private tokens = 0;
  private end: (turn: EndedTurn) => void = () => undefined;
  private fail: (error: Error) => void = () => undefined;

  constructor() {
    this.ended = new Promise((resolve, reject) => {
      this.end = resolve;
      this.fail = reject;
    });

    this.ended.catch(() => undefined);
  }

  readonly noticed = (method: string, params: unknown): void => {
    try {
      this.take(method, params);
    } catch {
      this.lost(NO_RESULT);
    }
  };

  readonly lost = (reason: string): void => {
    this.fail(new RequestError("agent", reason, this.complaints.text()));
  };

  answer({ status, error }: EndedTurn): unknown {
    if (status !== "completed") {
      const message = error?.message ?? NO_RESULT;

      throw new RequestError(codeOf(error?.codexErrorInfo), message, this.complaints.text());
    }

    try {
      return JSON.parse(this.said);
    } catch {
      return null;
    }
  }

  measured(model: string, since: number): void {
    log(`codex: small model ${model}: ${Date.now() - since} ms, ${this.tokens} tokens`);
  }

  private take(method: string, params: unknown): void {
    if (method === "item/completed") {
      const { item } = itemTold.parse(params);

      this.said = item.type === "agentMessage" ? String(item.text) : this.said;
    } else if (method === "thread/tokenUsage/updated") {
      this.tokens = usageTold.parse(params).tokenUsage.last.totalTokens;
    } else if (method === "turn/completed") {
      this.end(turnCompleted.parse(params).turn);
    }
  }
}

function pickedOf(models: Model[]): { model: string; effort: string | undefined } {
  const picked = models.find(({ model }) => model === MODEL) ?? usualOf(models);

  return { model: picked.model, effort: picked.supportedReasoningEfforts[0]?.reasoningEffort };
}

async function askThrough(link: Link, { instructions, text, form }: Question, hearing: Hearing) {
  const since = Date.now();

  await greet(link);

  const { model, effort } = pickedOf(await readModels(link));
  const start = { ...ALONE, model, baseInstructions: instructions };
  const { thread } = await link.request("thread/start", start, threadOpened);
  const input = [{ type: "text", text, text_elements: [] }];
  const turn = { threadId: thread.id, effort, input, outputSchema: form };

  await link.request("turn/start", turn, anything);

  const ended = await hearing.ended;

  hearing.measured(model, since);

  return hearing.answer(ended);
}

export async function askSmall(cli: string, question: Question): Promise<unknown> {
  const { signal } = question;
  const hearing = new Hearing();
  const { noticed, lost: ended, complaints } = hearing;
  const silent = { cli, signal, noticed, ended, complained: complaints.add };

  try {
    return await askSilently(silent, (link) => askThrough(link, question, hearing));
  } catch (error) {
    signal.throwIfAborted();

    throw error;
  }
}

export function codexSmall(cli: () => Promise<string>): Small {
  return { room: ROOM, answer: async (question) => askSmall(await cli(), question) };
}
