import { type Compared, type Link, compared, forked } from "../../compare";
import type { Known } from "../../provider";
import type { Line } from "../store";

export const WHY_MISSING = "The fake agent deletes a conversation when it plays the scenario gone.";

function linksOf(lines: Line[]): Link[] {
  return lines.map(({ uuid, said }) => ({ uuid, isMessage: said !== undefined }));
}

export function compare(lines: Line[], known: Known, why = WHY_MISSING): Compared {
  return compared(linksOf(lines), known, why);
}

export function compareForFork(lines: Line[], known: Known, why = WHY_MISSING): Compared {
  return forked(linksOf(lines), known, why);
}

export function upTo(lines: Line[], cutAt: string): Line[] {
  return lines.slice(0, lines.findIndex((l) => l.uuid === cutAt) + 1);
}

export function lastContext(lines: Line[]): string | undefined {
  return lines.findLast(({ context }) => context !== undefined)?.context;
}

export function firstSaid(lines: Line[]): string | undefined {
  return lines.find(({ said }) => said)?.said;
}
