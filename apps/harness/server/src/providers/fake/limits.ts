import { RequestError } from "../../protocol";
import type { Limits, LimitWindow } from "../provider";
import { type LimitsWay, limitsWays } from "./environment";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const SESSION_MINUTES = 5 * 60;
const WEEK_MINUTES = 7 * 24 * 60;
const SOON = 8_000;

let told: LimitWindow | undefined;
let soon = 0;

function session(used: number, left: number): LimitWindow {
  const resetsAt = Date.now() + left;

  return {
    id: "session",
    kind: "session",
    label: "Session",
    used,
    resetsAt,
    minutes: SESSION_MINUTES,
  };
}

function weekly(used: number, left: number, model?: string): LimitWindow {
  const resetsAt = Date.now() + left;
  const own = { id: "weekly", kind: "weekly", label: "Weekly" } as const;
  const window = { ...own, used, resetsAt, minutes: WEEK_MINUTES };
  const word = model?.toLowerCase();

  if (word === undefined) {
    return window;
  }

  return { ...window, id: `weekly_${word}`, label: `Weekly · ${model}`, model: word };
}

export function tellSession(used: number): LimitWindow[] {
  told = session(used, 2 * HOUR);

  return [told];
}

function soonOver(): LimitWindow {
  soon ||= Date.now() + SOON;

  return soon > Date.now() ? session(92, soon - Date.now()) : session(0, 5 * HOUR);
}

function withTold(windows: LimitWindow[]): LimitWindow[] {
  return windows.map((window) => (window.id === told?.id ? told : window));
}

function windowsOf(way: LimitsWay): LimitWindow[] {
  const usual = [session(38, 2 * HOUR + 10 * MINUTE), weekly(60, DAY + MINUTE)];

  switch (way) {
    case "empty":
      return [];
    case "weekly":
      return usual.slice(1);
    case "low":
      return [session(82, 3 * HOUR), weekly(94, 2 * DAY)];
    case "resets":
      return [soonOver(), weekly(60, DAY + MINUTE)];
    case "spend":
      return [...usual, { id: "spend", kind: "monthly", label: "Monthly spend", used: 45 }];
    default:
      return [weekly(9, DAY + MINUTE, "Large"), ...usual];
  }
}

export function forEver(signal: AbortSignal): Promise<never> {
  return new Promise((_, reject) => {
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  });
}

export function fakeLimits(hasNone: boolean): (signal: AbortSignal) => Promise<Limits> {
  let checks = 0;

  return async (signal) => {
    const ways = limitsWays();
    const way = hasNone ? "none" : (ways[Math.min(checks, ways.length - 1)] ?? "usual");

    checks += 1;

    switch (way) {
      case "none":
        return { kind: "none" };
      case "never":
        return forEver(signal);
      case "fail":
        throw new RequestError("agent", "The fake limits failed, as they were asked to.");
      case "signIn":
        throw new RequestError("signIn", "The fake agent is not signed in.");
      default:
        return { kind: "windows", plan: "Fake Max", windows: withTold(windowsOf(way)) };
    }
  };
}
