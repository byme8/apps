import type { Run, Shape } from "../link/types";

type Places = { order: readonly number[]; runs: Map<number, Run>; ends: Set<number> };

const known = new WeakMap<Shape, Places>();

function found(order: readonly number[], shape: Shape): Places {
  const firsts = new Map(shape.runs.map((run) => [run.first, run]));
  const runs = new Map<number, Run>();
  let now: Run | undefined;

  for (const entry of order) {
    now = firsts.get(entry) ?? now;

    if (now) {
      runs.set(entry, now);
    }

    now = entry === now?.last ? undefined : now;
  }

  return { order, runs, ends: new Set(shape.ends) };
}

export function placesOf(order: readonly number[], shape: Shape): Places {
  const last = known.get(shape);
  const places = last?.order === order ? last : found(order, shape);

  known.set(shape, places);

  return places;
}
