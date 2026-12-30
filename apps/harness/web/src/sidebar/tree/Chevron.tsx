import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronDownIcon } from "lucide-react";

import type { ThreadItem } from "../../link/types";
import { fold } from "../acts";

const TARGET = [
  "absolute flex size-5 items-center justify-center rounded-md hover:bg-accent",
  "[&>svg]:size-3 [&>svg]:text-muted-foreground",
].join(" ");

const SIGN = "transition-transform motion-reduce:transition-none";
const ROOT = 36;
const STEP = 12;
const MOST_STEPS = 4;
const TO_TITLE = 22;

export function indentOf(level: number): number {
  return ROOT + STEP * Math.min(level, MOST_STEPS);
}

export function Chevron({ thread }: { thread: ThreadItem }) {
  const { id, title, level, placed } = thread;
  const { below, isFolded } = placed;

  if (below === 0) {
    return null;
  }

  return (
    <button
      aria-label={`${isFolded ? "Unfold" : "Fold"} ${title}`}
      className={TARGET}
      onClick={(event) => {
        event.stopPropagation();

        if (event.detail < 2) {
          fold(id, !isFolded);
        }
      }}
      onMouseDown={(event) => event.preventDefault()}
      style={{ left: indentOf(level) - TO_TITLE }}
      tabIndex={-1}
      type="button"
    >
      <ChevronDownIcon aria-hidden className={cn(SIGN, isFolded && "-rotate-90")} />
    </button>
  );
}
