import { Tooltip } from "@base-ui/react/tooltip";
import { useEffect, useState } from "react";

import { followTips, type Tip } from "./tips";

const POPUP = [
  "relative flex max-w-80 whitespace-pre-line wrap-anywhere rounded-md border border-border",
  "bg-popover px-2 py-1 text-popover-foreground text-xs leading-snug shadow-md/5",
  "not-dark:bg-clip-padding",
].join(" ");

function sideOf({ dataset: { tipSide } }: HTMLElement): "bottom" | "left" | "top" {
  return tipSide === "bottom" || tipSide === "left" ? tipSide : "top";
}

export function Tooltips() {
  const [tip, setTip] = useState<Tip | null>(null);

  useEffect(() => followTips(setTip), []);

  if (!tip) {
    return null;
  }

  return (
    <Tooltip.Root open>
      <Tooltip.Portal aria-hidden="true">
        <Tooltip.Positioner
          anchor={tip.over}
          className="pointer-events-none z-[140] max-w-(--available-width)"
          side={sideOf(tip.over)}
          sideOffset={4}
        >
          <Tooltip.Popup className={POPUP} data-slot="tooltip-popup">
            {tip.text}
          </Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}
