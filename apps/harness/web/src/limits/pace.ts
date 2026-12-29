import type { LimitWindow } from "../link/types";

export type Pace = "ahead" | "on" | "under";

type Timed = Pick<LimitWindow, "resetsAt" | "minutes">;

const MINUTE = 60_000;
const NEAR = 5;

function timeOf({ resetsAt, minutes }: Timed, now: number) {
  if (resetsAt === null || minutes === null || minutes <= 0 || resetsAt <= now) {
    return null;
  }

  const length = minutes * MINUTE;

  return { length, left: Math.min(length, resetsAt - now) };
}

export function evenOf(window: Timed, now: number): number | null {
  const time = timeOf(window, now);

  return time && Math.round((100 * time.left) / time.length);
}

export function paceOf(window: Timed & Pick<LimitWindow, "used">, now: number): Pace | null {
  const time = timeOf(window, now);

  if (!time) {
    return null;
  }

  const { length, left } = time;
  const gap = window.used * length - 100 * (length - left);

  if (Math.abs(gap) <= NEAR * length) {
    return "on";
  }

  return gap > 0 ? "ahead" : "under";
}
