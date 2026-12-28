import type { Usage } from "../link/types";
import { cn } from "../ui/cn";
import { grouped, partOf, short, type Tone } from "./amounts";
import { LINE, SECTION } from "./rows";

const COLOURS: Record<Tone, string> = {
  usual: "bg-muted-foreground",
  nearly: "bg-[var(--warning)]",
  full: "bg-destructive",
};

export function Context({ usage: { used, size } }: { usage: Usage }) {
  const { part, tone } = partOf(used, size);
  const percent = Math.round(part * 100);
  const told = `Context: ${percent}% used\n${grouped(used)} of ${grouped(size)} tokens`;

  return (
    <div className={SECTION}>
      <div aria-label={told.replace("\n", ", ")} className={LINE} data-tip={told} role="group">
        <span className="shrink-0 text-muted-foreground">Context</span>
        <span
          aria-label="Context"
          aria-valuemax={100}
          aria-valuemin={0}
          aria-valuenow={percent}
          className="h-1 min-w-0 flex-1 overflow-hidden rounded-full bg-muted"
          role="meter"
        >
          <span
            className={cn("block h-full rounded-full", COLOURS[tone])}
            style={{ width: `${part * 100}%` }}
          />
        </span>
        <span className="shrink-0 tabular-nums">{`${short(used)} / ${short(size)}`}</span>
      </div>
    </div>
  );
}
