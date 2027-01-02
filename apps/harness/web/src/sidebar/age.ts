import { useSyncExternalStore } from "react";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

export function ageOf(used: number, now: number): string {
  const past = Math.max(now - used, 0);

  if (used === 0) {
    return "";
  }

  if (past < MINUTE) {
    return "now";
  }

  if (past < HOUR) {
    return `${Math.floor(past / MINUTE)}m`;
  }

  return past < DAY ? `${Math.floor(past / HOUR)}h` : `${Math.floor(past / DAY)}d`;
}

const told = new Set<() => void>();
let clock: ReturnType<typeof setInterval> | undefined;

export function eachMinute(tell: () => void): () => void {
  told.add(tell);
  clock ??= setInterval(() => told.forEach((one) => one()), MINUTE);

  return () => {
    told.delete(tell);

    if (told.size === 0) {
      clearInterval(clock);
      clock = undefined;
    }
  };
}

export function useAge(used: number): string {
  const age = (): string => ageOf(used, Date.now());

  return useSyncExternalStore(eachMinute, age, age);
}
