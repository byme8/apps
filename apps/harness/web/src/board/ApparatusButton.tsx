import { Button } from "@nobs/ui-kit-web/button";
import { SquareKanbanIcon } from "lucide-react";

import { useSeen } from "../link/store";
import { useNarrow } from "../shell/over";
import { switchTo } from "./acts";
import { tipOf, whyBlocked } from "./words";

export function ApparatusButton() {
  const apparatus = useSeen((seen) => seen.apparatus);
  const isListed = useSeen((seen) => seen.isListed);
  const isNarrow = useNarrow();
  const why = whyBlocked(apparatus, isListed);
  const { isOn } = apparatus;

  return (
    <Button
      aria-description={why ?? undefined}
      aria-disabled={why !== null || undefined}
      aria-label="Apparatus"
      aria-pressed={isOn}
      className="data-pressed:text-[var(--info)]"
      data-pressed={isOn ? "" : undefined}
      data-tip={why ?? tipOf(isOn)}
      onClick={() => why === null && switchTo(!isOn)}
      size={isNarrow ? "icon-sm" : "sm"}
      variant="ghost-muted"
    >
      {isNarrow ? <SquareKanbanIcon /> : "Apparatus"}
    </Button>
  );
}
