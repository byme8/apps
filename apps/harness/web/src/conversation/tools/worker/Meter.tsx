import type { WorkerProgress } from "../../../link/types";
import { amountOf } from "./words";

export function Meter({ progress }: { progress: WorkerProgress }) {
  const { done, total } = progress;
  const part = total > 0 ? Math.min(Math.max(done / total, 0), 1) : 0;
  const said = amountOf(progress);

  return (
    <span className="flex shrink-0 items-center gap-1.5 text-detail text-muted-foreground">
      <span
        aria-label="Progress"
        aria-valuemax={100}
        aria-valuemin={0}
        aria-valuenow={Math.round(part * 100)}
        aria-valuetext={said}
        className="h-1 w-10 overflow-hidden rounded-full bg-muted"
        role="progressbar"
      >
        <span
          className="block h-full rounded-full bg-[var(--accent-brand)]"
          style={{ width: `${part * 100}%` }}
        />
      </span>
      <span className="max-w-32 truncate tabular-nums">{said}</span>
    </span>
  );
}
