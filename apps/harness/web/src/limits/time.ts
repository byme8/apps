import type { LimitWindow } from "../link/types";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

type Resetting = Pick<LimitWindow, "resetsAt">;

function lasting(ms: number): string {
  const days = Math.floor(ms / DAY);
  const hours = Math.floor((ms % DAY) / HOUR);
  const minutes = Math.floor((ms % HOUR) / MINUTE);

  if (days > 0) {
    return `${days}d ${hours}h`;
  }

  return hours > 0 ? `${hours}h ${minutes}m` : `${minutes}m`;
}

function countdown(left: number, before: string): string {
  if (left <= 0) {
    return "resets now";
  }

  return left < MINUTE ? "Resets momentarily" : `${before} ${lasting(left)}`;
}

export function resetsIn({ resetsAt }: Resetting, now: number): string | null {
  return resetsAt === null ? null : countdown(resetsAt - now, "resets in");
}

function timeOf(at: Date, hour: "numeric" | "2-digit"): string {
  return at.toLocaleTimeString([], { hour, minute: "2-digit" });
}

export function momentOf(at: number, now: number): string {
  const then = new Date(at);
  const time = timeOf(then, "2-digit");

  if (then.toDateString() === new Date(now).toDateString()) {
    return time;
  }

  return `${then.toLocaleDateString([], { day: "numeric", month: "short" })} ${time}`;
}

function dayOf(at: Date): number {
  return Date.UTC(at.getFullYear(), at.getMonth(), at.getDate()) / DAY;
}

function dateOf(then: Date, today: Date): string {
  const isThisYear = then.getFullYear() === today.getFullYear();
  const day = { month: "numeric", day: "numeric" } as const;

  return then.toLocaleDateString([], isThisYear ? day : { ...day, year: "numeric" });
}

function upcoming(at: number, now: number): string {
  const then = new Date(at);
  const today = new Date(now);
  const time = timeOf(then, "numeric");

  switch (dayOf(then) - dayOf(today)) {
    case 0:
      return time;
    case 1:
      return `tomorrow at ${time}`;
    case -1:
      return `yesterday at ${time}`;
    default:
      return `${dateOf(then, today)} ${time}`;
  }
}

export function resetOf({ resetsAt }: Resetting, now: number): string | null {
  if (resetsAt === null) {
    return null;
  }

  return `${upcoming(resetsAt, now)} · ${countdown(resetsAt - now, "in")}`;
}

export function resetTold({ resetsAt }: Resetting, now: number): string | null {
  if (resetsAt === null) {
    return null;
  }

  const left = resetsAt - now;

  if (left < MINUTE) {
    return left <= 0 ? "Resets now" : "Resets momentarily";
  }

  const isToday = dayOf(new Date(resetsAt)) === dayOf(new Date(now));

  return `Resets ${isToday ? "at " : ""}${upcoming(resetsAt, now)}, in ${lasting(left)}`;
}
