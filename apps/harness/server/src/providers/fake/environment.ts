import type { Speed } from "../../protocol";

export const SPEED_VARIABLE = "HARNESS_FAKE_SPEED";
const OPEN_VARIABLE = "HARNESS_FAKE_OPEN_MS";

export function isSpeed(word: string | undefined): word is Speed {
  return word === "slow" || word === "real" || word === "fast";
}

export function usualSpeed(): Speed {
  const wanted = process.env[SPEED_VARIABLE];

  return isSpeed(wanted) ? wanted : "real";
}

export function openDelayMs(): number {
  const wanted = Number(process.env[OPEN_VARIABLE]);

  return Number.isFinite(wanted) && wanted > 0 ? wanted : 0;
}
