import type { Speed } from "../../protocol";

export const SPEED_VARIABLE = "HARNESS_FAKE_SPEED";
const OPEN_VARIABLE = "HARNESS_FAKE_OPEN_MS";
const CACHE_VARIABLE = "HARNESS_FAKE_CACHE_SECONDS";

const SMALL_VARIABLE = "HARNESS_FAKE_SMALL";
const ROOM_VARIABLE = "HARNESS_FAKE_ROOM";
const ROOM = 240_000;
const SITE_VARIABLE = "HARNESS_FAKE_SITE";
const SITE = "http://localhost:4173/";

const SMALL_WAYS = ["answer", "slow", "fail", "refuse", "limit", "wrong", "never"] as const;

export type SmallWay = (typeof SMALL_WAYS)[number];

const LIMITS_VARIABLE = "HARNESS_FAKE_LIMITS";

const LIMITS_WAYS = [
  "usual",
  "weekly",
  "low",
  "spend",
  "empty",
  "none",
  "signIn",
  "fail",
  "never",
  "resets",
] as const;

export type LimitsWay = (typeof LIMITS_WAYS)[number];

const OFFER_VARIABLE = "HARNESS_FAKE_OFFER";
const OFFER_WAYS = ["told", "fail", "never"] as const;

const WITHOUT_TOOLS_VARIABLE = "HARNESS_FAKE_WITHOUT_TOOLS";
const WITHOUT_FORK_VARIABLE = "HARNESS_FAKE_WITHOUT_FORK";

export type OfferWay = (typeof OFFER_WAYS)[number];

const FIRST_VARIABLE = "HARNESS_FAKE_FIRST";
const SECOND_VARIABLE = "HARNESS_FAKE_SECOND";

const FIRST_WAYS = ["ready", "missing", "old", "unusable"] as const;
const SECOND_WAYS = [...FIRST_WAYS, "none"] as const;

export type AgentWay = (typeof SECOND_WAYS)[number];

export function hasHarnessTools(agent: string): boolean {
  return !(process.env[WITHOUT_TOOLS_VARIABLE] ?? "").split(",").includes(agent);
}

export function canFork(agent: string): boolean {
  return !(process.env[WITHOUT_FORK_VARIABLE] ?? "").split(",").includes(agent);
}

export function firstWay(): AgentWay {
  return FIRST_WAYS.find((way) => way === process.env[FIRST_VARIABLE]) ?? "ready";
}

export function secondWay(): AgentWay {
  return SECOND_WAYS.find((way) => way === process.env[SECOND_VARIABLE]) ?? "ready";
}

let chosen: SmallWay | undefined;

export function smallWay(): SmallWay {
  return chosen ?? SMALL_WAYS.find((way) => way === process.env[SMALL_VARIABLE]) ?? "answer";
}

export function chooseSmallWay(way: SmallWay): void {
  chosen = way;
}

export function limitsWays(): LimitsWay[] {
  const wanted = (process.env[LIMITS_VARIABLE] ?? "").split(",");

  return wanted.flatMap((word) => LIMITS_WAYS.find((way) => way === word) ?? []);
}

export function offerWay(): OfferWay {
  return OFFER_WAYS.find((way) => way === process.env[OFFER_VARIABLE]) ?? "told";
}

export function smallRoom(): number {
  const wanted = Number(process.env[ROOM_VARIABLE]);

  return Number.isFinite(wanted) && wanted > 0 ? wanted : ROOM;
}

export function fakeSite(): string {
  return process.env[SITE_VARIABLE] ?? SITE;
}

export function isSpeed(word: string | undefined): word is Speed {
  return word === "slow" || word === "real" || word === "fast";
}

export function usualSpeed(): Speed {
  const wanted = process.env[SPEED_VARIABLE];

  return isSpeed(wanted) ? wanted : "real";
}

export function cacheSeconds(): number | undefined {
  const wanted = Number(process.env[CACHE_VARIABLE]);

  return Number.isFinite(wanted) && wanted > 0 ? wanted : undefined;
}

export function openDelayMs(): number {
  const wanted = Number(process.env[OPEN_VARIABLE]);

  return Number.isFinite(wanted) && wanted > 0 ? wanted : 0;
}
