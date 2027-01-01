import { ZoomInIcon, ZoomOutIcon } from "lucide-react";

import { Button } from "../button";
import { cn } from "../cn";
import type { ZoomStep } from "./gestures";
import { LEAST_ZOOM, MOST_ZOOM } from "./levels";

type ZoomButtonsProps = {
  level: number;
  onStep: (step: ZoomStep) => void;
  className?: string;
};

export function ZoomButtons({ level, onStep, className }: ZoomButtonsProps) {
  const percent = `${String(Math.round(level * 100))}%`;

  return (
    <div aria-label="Zoom" className={cn("flex shrink-0 items-center", className)} role="group">
      <Button
        aria-disabled={level <= LEAST_ZOOM}
        aria-label="Zoom out"
        data-tip="Zoom out"
        onClick={() => onStep("out")}
        size="icon-sm"
        variant="ghost"
      >
        <ZoomOutIcon />
      </Button>
      <Button
        aria-label={`Zoom ${percent}, back to 100%`}
        className="w-12 px-0 tabular-nums"
        data-tip="Back to 100%"
        onClick={() => onStep("whole")}
        variant="ghost-muted"
      >
        {percent}
      </Button>
      <Button
        aria-disabled={level >= MOST_ZOOM}
        aria-label="Zoom in"
        data-tip="Zoom in"
        onClick={() => onStep("in")}
        size="icon-sm"
        variant="ghost"
      >
        <ZoomInIcon />
      </Button>
    </div>
  );
}
