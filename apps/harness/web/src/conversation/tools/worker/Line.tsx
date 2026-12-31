import { cn } from "@nobs/ui-kit-web/cn";
import type { ReactNode } from "react";

import { Sign } from "../../../details/Sign";
import type { RunState } from "../../../link/types";
import { timeOf } from "./words";

export const LINE = "flex min-h-6 min-w-0 gap-2 text-small";
export const CODE = "font-mono text-detail";
export const BESIDE_SIGN = "ps-6";

type TimeProps = { ms: number | null; isRunning: boolean };

export function Time({ ms, isRunning }: TimeProps) {
  return ms === null ? null : (
    <span className="shrink-0 text-detail text-muted-foreground tabular-nums">
      {timeOf(ms, isRunning)}
    </span>
  );
}

type LineProps = {
  state: RunState;
  name: string;
  detail?: string | null | undefined;
  isCode?: boolean;
  wraps?: boolean;
  aside?: ReactNode;
  ms: number | null;
};

export function Line({ state, name, detail, isCode, wraps, aside, ms }: LineProps) {
  const isRunning = state === "working";

  return (
    <div className={cn(LINE, wraps ? "items-start py-0.5" : "items-center")}>
      <span className={cn("flex", wraps && "py-px")}>
        <Sign state={state} />
      </span>
      <span className="sr-only">{state}</span>
      <span
        className={cn(
          "readable min-w-0",
          isCode && CODE,
          wraps ? "max-h-40 overflow-y-auto whitespace-pre-wrap wrap-anywhere" : "truncate",
          detail && "max-w-1/2 shrink-0",
        )}
      >
        {wraps ? name : name.replaceAll("\n", " ")}
      </span>
      <span className={cn("readable min-w-0 flex-1 truncate text-muted-foreground", CODE)}>
        {detail}
      </span>
      {aside}
      <Time isRunning={isRunning} ms={ms} />
    </div>
  );
}
