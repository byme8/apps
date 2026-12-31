import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import {
  ActivityIcon,
  CogIcon,
  type LucideIcon,
  SquareIcon,
  TerminalIcon,
  UnplugIcon,
} from "lucide-react";

import { intendHere } from "../../link/store";
import type { Work } from "../../link/types";
import { lasted, secondsOf, spoken } from "../amounts";
import { ASIDE, NAME, ROW } from "../rows";
import { Sign } from "../Sign";
import { KINDS, tipOf } from "./words";

const ICONS: Record<Work["kind"], LucideIcon> = {
  command: TerminalIcon,
  monitor: ActivityIcon,
  process: UnplugIcon,
  worker: CogIcon,
};

function Stop({ work }: { work: Work }) {
  const { id, name, isStopping } = work;

  return (
    <Button
      aria-label={`Stop ${name}`}
      className="size-6 sm:size-6 [&_svg]:size-2.5!"
      data-tip={isStopping ? "Stopping" : "Stop"}
      disabled={isStopping}
      onClick={() => intendHere((thread) => ({ kind: "stopWork", thread, work: id }))}
      size="icon-sm"
      variant="ghost-muted"
    >
      <SquareIcon fill="currentColor" />
    </Button>
  );
}

type WorkRowProps = { work: Work; now: number; tipSide: "left" | "top" };

export function WorkRow({ work, now, tipSide }: WorkRowProps) {
  const { kind, name, state } = work;
  const seconds = secondsOf(work, now);
  const Icon = ICONS[kind];

  return (
    <li className={cn(ROW, "gap-1 pr-1")}>
      <span
        aria-label={[KINDS[kind], name, state, spoken(seconds)].join(", ")}
        className="flex h-full min-w-0 flex-1 items-center gap-2 [&>svg]:size-3.5"
        data-tip={tipOf(work)}
        data-tip-side={tipSide}
        role="img"
      >
        <Sign state={state} />
        <Icon aria-hidden className="shrink-0 text-muted-foreground" />
        <span className={NAME}>{name}</span>
        <span className={cn(ASIDE, "tabular-nums")}>{lasted(seconds)}</span>
      </span>
      <span className="flex size-6 shrink-0">{state === "working" && <Stop work={work} />}</span>
    </li>
  );
}
