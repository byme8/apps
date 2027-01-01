import type { Seen } from "../../link/apply";
import type { Run } from "../../link/types";
import { isAtWork } from "./atWork";
import type { ToolRow } from "./words";

export function isGoingOn({ first, last }: Run, seen: Seen): boolean {
  if (!isAtWork(seen)) {
    return false;
  }

  const { order, rows } = seen;
  const inside = order.slice(order.indexOf(first), order.indexOf(last) + 1);

  return inside.some((entry) => {
    const row = rows.get(entry);

    return row?.kind === "tool" && row.outcome === "running";
  });
}

export function latestIn(run: Run, seen: Seen): ToolRow | null {
  const isLatest = seen.order.at(-1) === run.last && isAtWork(seen);
  const row = seen.rows.get(run.last);

  return row?.kind === "tool" && (isLatest || isGoingOn(run, seen)) ? row : null;
}
