import type { Scope } from "./types";

export function keyOf({ thread, subAgent }: Scope, entry?: number): string {
  return JSON.stringify([thread, subAgent, entry ?? null]);
}
