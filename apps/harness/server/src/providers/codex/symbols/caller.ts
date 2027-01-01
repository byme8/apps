import type { Level } from "../../../protocol/agents";
import { LEVELS } from "../../../protocol/agents";
import { MODES } from "../options/modes";
import type { Requests } from "../permissions/requests";
import type { Rows } from "../tools/rows";

export type Caller = {
  readonly rows: Rows;
  readonly requests: Requests;
  readonly level: () => Level;
};

export type CallerOf = (agent: string | undefined) => Caller | undefined;

export function levelOf(mode: string | undefined): Level {
  return MODES.find(({ value }) => value === mode)?.level ?? "asks";
}

export function stricter(one: Level, other: Level): Level {
  return LEVELS.indexOf(one) < LEVELS.indexOf(other) ? one : other;
}
