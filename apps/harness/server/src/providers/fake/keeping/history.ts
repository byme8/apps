import { type Compared, compared } from "../../compare";
import type { Known } from "../../provider";
import type { Line } from "../store";

export const WHY_MISSING = "The fake agent deletes a conversation when it plays the scenario gone.";

export function compare(lines: Line[], known: Known, why = WHY_MISSING): Compared {
  const chain = lines.map(({ uuid, said }) => ({ uuid, isMessage: said !== undefined }));

  return compared(chain, known, why);
}

export function lastContext(lines: Line[]): string | undefined {
  return lines.findLast(({ context }) => context !== undefined)?.context;
}

export function firstSaid(lines: Line[]): string | undefined {
  return lines.find(({ said }) => said)?.said;
}
