import { LEVELS, type Level } from "../protocol/agents";

type Levelled = { level: Level };

const rankOf = ({ level }: Levelled): number => LEVELS.indexOf(level);

export function nextStricter<T extends Levelled>(
  offered: readonly T[],
  from: Level,
): T | undefined {
  const strictest = LEVELS.indexOf("asks");
  const highest = LEVELS.indexOf(from);

  return offered
    .filter((mode) => rankOf(mode) >= strictest && rankOf(mode) < highest)
    .toSorted((one, other) => rankOf(other) - rankOf(one))[0];
}
