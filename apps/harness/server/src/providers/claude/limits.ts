import { tmpdir } from "node:os";

import { type Query, type SDKUserMessage, query } from "@anthropic-ai/claude-agent-sdk";

import { isObject } from "../../calls";
import { RequestError } from "../../protocol";
import type { Limits, LimitWindow } from "../provider";
import type { LiveLimits } from "./live";
import { isSignedOut } from "./session/query";

const NOT_SIGNED_IN = "Claude Agent is not signed in.";
const NOT_ALLOWED = "Claude Agent may not read the limits of this account.";
const NOT_UNDERSTOOD = "Claude Agent told its limits in a way that is not understood.";

const SESSION_MINUTES = 5 * 60;
const WEEK_MINUTES = 7 * 24 * 60;

export type About = Omit<LimitWindow, "used" | "resetsAt">;
type Read = { limits: Limits; scoped: LimitWindow[]; models: number | undefined };
type Kept = { account: string; scoped: LimitWindow[] };

export const SESSION: About = {
  id: "five_hour",
  kind: "session",
  label: "Session",
  minutes: SESSION_MINUTES,
};

export const WEEK: About = {
  id: "seven_day",
  kind: "weekly",
  label: "Weekly",
  minutes: WEEK_MINUTES,
};

const SPEND: About = { id: "monthly_spend", kind: "monthly", label: "Monthly spend" };

function notUnderstood(): RequestError {
  return new RequestError("agent", NOT_UNDERSTOOD);
}

function fieldsOf(told: unknown): Record<string, unknown> | undefined {
  if (told === null || told === undefined) {
    return undefined;
  }

  if (!isObject(told)) {
    throw notUnderstood();
  }

  return told;
}

function numberOf(told: unknown): number | undefined {
  if (told === null || told === undefined) {
    return undefined;
  }

  if (typeof told !== "number" || !Number.isFinite(told)) {
    throw notUnderstood();
  }

  return told;
}

function resetOf(told: unknown): number | undefined {
  if (told === null || told === undefined) {
    return undefined;
  }

  const at = typeof told === "string" ? Date.parse(told) : Number.NaN;

  if (!Number.isFinite(at)) {
    throw notUnderstood();
  }

  return at;
}

export function windowOf(about: About, used: number | undefined, resetsAt?: number): LimitWindow[] {
  if (used === undefined) {
    return [];
  }

  const whole = Math.round(Math.min(Math.max(used, 0), 100));

  return [{ ...about, used: whole, ...(resetsAt === undefined ? {} : { resetsAt }) }];
}

function timed(about: About, told: unknown): LimitWindow[] {
  const fields = fieldsOf(told);

  if (!fields) {
    return [];
  }

  return windowOf(about, numberOf(fields.utilization), resetOf(fields.resets_at));
}

function ofModel(told: unknown): LimitWindow[] {
  const name = fieldsOf(told)?.display_name;

  if (typeof name !== "string") {
    throw notUnderstood();
  }

  const model = name.toLowerCase().replaceAll(/[^a-z0-9]+/g, "_");
  const about = { ...WEEK, id: `seven_day_${model}`, label: `Weekly · ${name}`, model };

  return timed(about, told);
}

function scopedIn(told: unknown, before: LimitWindow[]): LimitWindow[] {
  if (told === null || told === undefined) {
    return before.filter(({ resetsAt }) => resetsAt === undefined || resetsAt > Date.now());
  }

  if (!Array.isArray(told)) {
    throw notUnderstood();
  }

  return told.flatMap(ofModel);
}

function spent(told: unknown): LimitWindow[] {
  const extra = fieldsOf(told);

  if (extra?.is_enabled !== true) {
    return [];
  }

  const used = numberOf(extra.used_credits);
  const limit = numberOf(extra.monthly_limit) ?? 0;
  const part = used !== undefined && limit > 0 ? (100 * used) / limit : undefined;

  return windowOf(SPEND, part ?? numberOf(extra.utilization));
}

export function limitsOf(told: unknown, plan: string | undefined, before: LimitWindow[]): Read {
  const answer = fieldsOf(told);

  if (typeof answer?.rate_limits_available !== "boolean") {
    throw notUnderstood();
  }

  if (!answer.rate_limits_available) {
    if (typeof answer.subscription_type === "string") {
      throw new RequestError("agent", NOT_ALLOWED);
    }

    return { limits: { kind: "none" }, scoped: [], models: 0 };
  }

  const limits = fieldsOf(answer.rate_limits);

  if (!limits) {
    throw notUnderstood();
  }

  const scoped = scopedIn(limits.model_scoped, before);
  const models = Array.isArray(limits.model_scoped) ? limits.model_scoped.length : undefined;

  const windows = [
    ...timed(SESSION, limits.five_hour),
    ...timed(WEEK, limits.seven_day),
    ...scoped,
    ...spent(limits.extra_usage),
  ];

  return { limits: { kind: "windows", ...(plan ? { plan } : {}), windows }, scoped, models };
}

const silent: AsyncIterable<SDKUserMessage> = {
  [Symbol.asyncIterator]: () => ({ next: () => new Promise(() => undefined) }),
};

function startQuery(cli: string, abortController: AbortController): Query {
  return query({
    prompt: silent,
    options: {
      pathToClaudeCodeExecutable: cli,
      abortController,
      persistSession: false,
      settingSources: ["user"],
      settings: { disableAllHooks: true },
      settingsDelivery: "initialize",
      mcpServers: {},
      strictMcpConfig: true,
      tools: [],
      cwd: tmpdir(),
    },
  });
}

async function read(running: Query, kept: Kept): Promise<Read & Kept> {
  const { account } = await running.initializationResult();

  if (isSignedOut(account)) {
    throw new RequestError("signIn", NOT_SIGNED_IN);
  }

  const { email, organization, subscriptionType } = account;
  const own = JSON.stringify([email, organization, subscriptionType]);

  const told = await running.usage_EXPERIMENTAL_MAY_CHANGE_DO_NOT_RELY_ON_THIS_API_YET({
    skipBehaviors: true,
  });

  const before = own === kept.account ? kept.scoped : [];

  return { ...limitsOf(told, subscriptionType, before), account: own };
}

async function ask(cli: string, signal: AbortSignal, kept: Kept): Promise<Read & Kept> {
  signal.throwIfAborted();

  const abortController = new AbortController();
  const running = startQuery(cli, abortController);

  const stop = (): void => {
    abortController.abort();
    running.close();
  };

  signal.addEventListener("abort", stop, { once: true });

  try {
    return await read(running, kept);
  } finally {
    signal.removeEventListener("abort", stop);
    stop();
  }
}

export function claudeLimits(
  cli: () => Promise<string>,
  live: LiveLimits,
): (signal: AbortSignal) => Promise<Limits> {
  let kept: Kept = { account: "", scoped: [] };

  return async (signal) => {
    kept = { ...kept, scoped: live.takeOver(kept.scoped) };

    const { limits, account, scoped, models } = await ask(await cli(), signal, kept);

    if (models !== undefined || account !== kept.account) {
      live.knows(models === 1 ? scoped[0] : undefined);
    }

    kept = { account, scoped: live.takeOver(scoped) };

    return limits;
  };
}
