import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronDownIcon } from "lucide-react";
import { useState } from "react";

import { lasted, secondsOf } from "../details/amounts";
import { WorkRow } from "../details/background/WorkRow";
import { runningLine } from "../details/background/words";
import { useNow } from "../details/clock";
import { ASIDE, NAME, PRESSED, ROW } from "../details/rows";
import { Sign } from "../details/Sign";
import { useSeen } from "../link/store";
import type { Work } from "../link/types";
import { keepFocus } from "../requests/focus";
import { useIsShort, usePlace } from "../requests/view";

const NONE: Work[] = [];

type CountProps = { work: Work[]; now: number; isOpen: boolean; onToggle: () => void };

function Count({ work, now, isOpen, onToggle }: CountProps) {
  const longest = Math.max(...work.map((one) => secondsOf(one, now)));

  return (
    <button
      aria-expanded={isOpen}
      className={cn(ROW, PRESSED, "gap-2")}
      onClick={onToggle}
      onMouseDown={keepFocus}
      type="button"
    >
      <Sign state="working" />
      <span className={NAME}>{runningLine(work)}</span>
      <span className={cn(ASIDE, "tabular-nums")}>{lasted(longest)}</span>
      <span className="flex size-6 shrink-0 items-center justify-center">
        <ChevronDownIcon
          aria-hidden
          className={cn("size-4 text-muted-foreground", !isOpen && "-rotate-90")}
        />
      </span>
    </button>
  );
}

function Lines({ work }: { work: Work[] }) {
  const [isOpen, setOpen] = useState(false);
  const now = useNow(true);
  const isOne = work.length === 1;

  return (
    <section aria-label="Running in the background" className="column shrink-0 pt-1">
      {!isOne && <Count isOpen={isOpen} now={now} onToggle={() => setOpen(!isOpen)} work={work} />}
      {(isOne || isOpen) && (
        <ul className={cn("max-h-[24vh] overflow-y-auto overscroll-contain", !isOne && "ps-6")}>
          {work.map((one) => (
            <WorkRow key={one.id} now={now} tipSide="top" work={one} />
          ))}
        </ul>
      )}
    </section>
  );
}

export function Running() {
  const thread = useSeen(({ scope }) => scope?.thread);
  const all = useSeen(({ details }) => details?.background ?? NONE);
  const isUnfolded = usePlace()?.isFolded === false;
  const isTight = useIsShort() && isUnfolded;
  const work = all.filter(({ state }) => state === "working");

  return work.length === 0 || isTight ? null : <Lines key={thread} work={work} />;
}
