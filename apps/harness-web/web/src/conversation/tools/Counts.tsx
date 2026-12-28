import type { Counts as Counted } from "../../link/types";

export function Counts({ counts: { added, removed } }: { counts: Counted }) {
  return (
    <span
      aria-label={`${added} added, ${removed} removed`}
      className="inline-flex shrink-0 items-center gap-1.5 text-small tabular-nums"
      role="group"
    >
      <span className="text-success">+{added}</span>
      <span className="text-destructive-foreground">-{removed}</span>
    </span>
  );
}
