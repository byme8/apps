import { cn } from "@nobs/ui-kit-web/cn";
import { CircleEllipsisIcon, CirclePauseIcon, CircleStopIcon, type LucideIcon } from "lucide-react";

import type { BoardLabel } from "../link/types";
import { SIGNS } from "../sidebar/StateSlot";
import { LABELS } from "./words";

type Sign = { icon: LucideIcon; color: string };

const LOOKS: Record<BoardLabel, Sign> = {
  permission: SIGNS.waiting,
  question: SIGNS.asking,
  message: SIGNS.held,
  decide: SIGNS.asking,
  check: SIGNS.finished,
  reply: { icon: CircleEllipsisIcon, color: "text-[var(--info)]" },
  stopped: { icon: CircleStopIcon, color: "text-muted-foreground" },
  failed: SIGNS.failed,
  waiting: { icon: CirclePauseIcon, color: "text-muted-foreground" },
};

export function Label({ label }: { label: BoardLabel }) {
  const { icon: Icon, color } = LOOKS[label];

  return (
    <span className={cn("flex items-center gap-1 font-medium text-small", color)}>
      <Icon
        aria-hidden
        className="size-3.5 shrink-0 fill-current [&>:not(:first-child)]:stroke-card"
      />
      {LABELS[label]}
    </span>
  );
}
