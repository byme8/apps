import { GaugeIcon, TrendingDownIcon, TrendingUpIcon } from "lucide-react";

import type { Pace } from "./pace";

const PACES = {
  ahead: {
    label: "Ahead of pace: spending faster than the window elapses",
    Icon: TrendingUpIcon,
  },
  on: { label: "On pace with the window", Icon: GaugeIcon },
  under: {
    label: "Under pace: headroom left for the rest of the window",
    Icon: TrendingDownIcon,
  },
} as const;

export function PaceIcon({ pace }: { pace: Pace }) {
  const { label, Icon } = PACES[pace];

  return (
    <span
      aria-label={label}
      className="inline-flex text-muted-foreground"
      data-tip={label}
      role="img"
    >
      <Icon aria-hidden className="size-3.5" />
    </span>
  );
}
