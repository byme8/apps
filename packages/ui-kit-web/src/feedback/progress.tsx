import { Progress as Base } from "@base-ui/react/progress";
import type { ReactNode } from "react";

const RUNNING = [
  "data-indeterminate:w-1/3 data-indeterminate:animate-passing",
  "motion-reduce:data-indeterminate:w-full motion-reduce:data-indeterminate:animate-none",
  "motion-reduce:data-indeterminate:opacity-50",
].join(" ");

type ProgressProps = { detail?: ReactNode; label: string; max?: number; value: number | null };

export function Progress({ detail, label, max = 100, value }: ProgressProps) {
  return (
    <Base.Root
      className="flex flex-col gap-1.5 text-sm"
      data-slot="progress"
      max={max}
      value={value}
    >
      <div className="flex items-baseline justify-between gap-3">
        <Base.Label className="font-medium">{label}</Base.Label>
        {detail && <span className="text-muted-foreground text-xs tabular-nums">{detail}</span>}
      </div>
      <Base.Track className="h-1.5 overflow-hidden rounded-full bg-muted">
        <Base.Indicator className={`h-full rounded-full bg-primary ${RUNNING}`} />
      </Base.Track>
    </Base.Root>
  );
}
