import type { RunState } from "../link/types";

const SECOND = 1_000;
const MINUTE = 60;
const HOUR = 60 * MINUTE;
const NEARLY_FULL = 0.8;
const FULL = 0.9;

const ENDED: RunState[] = ["done", "failed", "stopped", "ended"];

type Run = { state: RunState; started: number; ended: number | null };

export function grouped(count: number): string {
  return String(count).replaceAll(/\B(?=(\d{3})+$)/g, ",");
}

export function short(count: number): string {
  if (count < 1_000) {
    return String(count);
  }

  if (count < 1_000_000) {
    return `${Math.floor(count / 1_000)}k`;
  }

  return `${Math.floor(count / 100_000) / 10}M`;
}

function padded(count: number): string {
  return String(count).padStart(2, "0");
}

export function secondsOf({ started, ended }: Run, now: number): number {
  return Math.floor(Math.max((ended ?? now) - started, 0) / SECOND);
}

export function lasted(seconds: number): string {
  if (seconds < MINUTE) {
    return `${seconds}s`;
  }

  if (seconds < HOUR) {
    return `${Math.floor(seconds / MINUTE)}m ${padded(seconds % MINUTE)}s`;
  }

  return `${Math.floor(seconds / HOUR)}h ${padded(Math.floor((seconds % HOUR) / MINUTE))}m`;
}

function counted(count: number, unit: string): string {
  return `${count} ${unit}${count === 1 ? "" : "s"}`;
}

export function spoken(seconds: number): string {
  const minutes = Math.floor(seconds / MINUTE);

  if (seconds < MINUTE) {
    return counted(seconds, "second");
  }

  if (seconds < HOUR) {
    return `${counted(minutes, "minute")} ${counted(seconds % MINUTE, "second")}`;
  }

  return `${counted(Math.floor(seconds / HOUR), "hour")} ${counted(minutes % MINUTE, "minute")}`;
}

export function countsOf(runs: readonly Run[]): string {
  const said = (state: RunState): string[] => {
    const count = runs.filter((run) => run.state === state).length;

    return count > 0 ? [`${count} ${state}`] : [];
  };

  return said("working")[0] ?? ENDED.flatMap(said).join(", ");
}

export function contextTold(context: number): string {
  return `Context: ${grouped(context)} tokens`;
}

export type Tone = "usual" | "nearly" | "full";

export function partOf(used: number, size: number): { part: number; tone: Tone } {
  const part = Math.min(Math.max(used / Math.max(size, 1), 0), 1);

  if (part >= FULL) {
    return { part, tone: "full" };
  }

  return { part, tone: part >= NEARLY_FULL ? "nearly" : "usual" };
}
