import { cn } from "@nobs/ui-kit-web/cn";

import type { Usage } from "../link/types";
import { grouped, partOf, short, type Tone } from "./amounts";
import { LINE, SECTION } from "./rows";

export const COLOURS: Record<Tone, string> = {
  usual: "bg-muted-foreground",
  nearly: "bg-[var(--warning)]",
  full: "bg-destructive",
};

function Compacting({ at, used }: { at: number; used: number }) {
  const left = Math.max(at - used, 0);
  const told = `The agent compacts the conversation by itself at ${grouped(at)} tokens`;

  return (
    <div className={cn(LINE, "text-muted-foreground")} data-tip={told}>
      <span className="min-w-0 flex-1 truncate">{`Auto-compacts at ${short(at)}`}</span>
      <span className="shrink-0 tabular-nums">{`${short(left)} left`}</span>
    </div>
  );
}

export function Context({ usage: { used, size, compactsAt } }: { usage: Usage }) {
  const { part, tone } = partOf(used, size);
  const percent = Math.round(part * 100);
  const told = `Context: ${percent}% used\n${grouped(used)} of ${grouped(size)} tokens`;
  const isAt = compactsAt === null ? null : partOf(compactsAt, size).part;

  return (
    <div className={SECTION}>
      <div aria-label={told.replace("\n", ", ")} className={LINE} data-tip={told} role="group">
        <span className="shrink-0 text-muted-foreground">Context</span>
        <span
          aria-label="Context"
          aria-valuemax={100}
          aria-valuemin={0}
          aria-valuenow={percent}
          className="relative h-1 min-w-0 flex-1 rounded-full bg-muted"
          role="meter"
        >
          <span
            className={cn("block h-full rounded-full", COLOURS[tone])}
            style={{ width: `${part * 100}%` }}
          />
          {isAt !== null && (
            <span
              aria-hidden
              className="absolute -top-0.5 h-2 w-0.5 -translate-x-1/2 rounded-full bg-foreground/60"
              style={{ left: `${isAt * 100}%` }}
            />
          )}
        </span>
        <span className="shrink-0 tabular-nums">{`${short(used)} / ${short(size)}`}</span>
      </div>
      {compactsAt !== null && <Compacting at={compactsAt} used={used} />}
    </div>
  );
}
