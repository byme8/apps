import { cn } from "@nobs/ui-kit-web/cn";
import {
  CircleAlertIcon,
  CircleCheckIcon,
  CircleDashedIcon,
  CircleMinusIcon,
  type LucideIcon,
} from "lucide-react";

import type { RunState } from "../link/types";

const FILLED = "fill-current [&>:not(:first-child)]:stroke-popover";

const SIGNS: Record<RunState, [icon: LucideIcon, look: string]> = {
  working: [
    CircleDashedIcon,
    "animate-[spin_3s_linear_infinite] text-[var(--accent-brand)] motion-reduce:animate-none",
  ],
  done: [CircleCheckIcon, `${FILLED} text-[var(--success)]`],
  failed: [CircleAlertIcon, `${FILLED} text-destructive-foreground`],
  stopped: [CircleMinusIcon, `${FILLED} text-muted-foreground`],
  ended: [CircleCheckIcon, `${FILLED} text-muted-foreground`],
};

export function Sign({ state }: { state: RunState }) {
  const [Icon, look] = SIGNS[state];

  return (
    <span className="flex size-4 shrink-0 items-center justify-center">
      <Icon aria-hidden className={cn("size-3.5", look)} />
    </span>
  );
}
