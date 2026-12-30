import { cn } from "@nobs/ui-kit-web/cn";

import { useNow } from "../../limits/clock";
import { openUsage } from "../../limits/open";
import { useSeen } from "../../link/store";
import { closeOver } from "../../shell/over";
import { COLOURS } from "../Context";
import { LINE, PRESSED, SECTION } from "../rows";
import { type LimitRow, modelOf, rowsOf } from "./rows";

const ROW = "col-span-3 grid w-full grid-cols-subgrid rounded-lg text-left";

function open(): void {
  closeOver();
  openUsage();
}

function Bar({ left, even, tone }: NonNullable<LimitRow["bar"]>) {
  return (
    <span className="relative h-1 rounded-full bg-muted">
      <span
        className={cn("block h-full rounded-full", COLOURS[tone])}
        data-tone={tone}
        style={{ width: `${left}%` }}
      />
      {even !== null && (
        <span
          className="absolute -top-0.5 h-2 w-0.5 -translate-x-1/2 rounded-full bg-foreground/60"
          style={{ left: `clamp(1px, ${even}%, calc(100% - 1px))` }}
        />
      )}
    </span>
  );
}

function Row({ row: { label, value, tip, bar } }: { row: LimitRow }) {
  return (
    <button
      aria-label={tip.replaceAll("\n", ", ")}
      className={cn(LINE, ROW, PRESSED)}
      data-tip={tip}
      data-tip-side="left"
      onClick={open}
      type="button"
    >
      <span className="max-w-28 truncate text-muted-foreground">{label}</span>
      {bar && <Bar {...bar} />}
      <span className={cn("text-right tabular-nums", !bar && "col-span-2 text-muted-foreground")}>
        {value}
      </span>
    </button>
  );
}

export function Limits({ agent }: { agent: string }) {
  const limits = useSeen((seen) => seen.limits);
  const model = useSeen(({ options }) => modelOf(options, agent));
  const now = useNow();
  const rows = rowsOf(limits, { agent, model }, now);

  if (rows.length === 0) {
    return null;
  }

  return (
    <div className={SECTION}>
      <div
        aria-label="Usage limits"
        className="grid grid-cols-[auto_minmax(3rem,1fr)_auto] gap-x-2.5"
        role="group"
      >
        {rows.map((row) => (
          <Row key={row.id} row={row} />
        ))}
      </div>
    </div>
  );
}
