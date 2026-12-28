import type { Batch, Change } from "../../../web/src/link/types";
import { LIST, said, whole } from "../../../web/test/fixtures";

const TALK = [
  said("Why does the list jump?", "user"),
  said("The list and the cache disagree. I clear both."),
];

const AT_REST = LIST.filter(({ item }) => item.mark !== "working");

export function pictured(...changes: Change[]): Batch {
  const base = whole(1, { rows: TALK }, AT_REST);

  return { ...base, changes: [...base.changes, ...changes] };
}
