import { cn } from "@nobs/ui-kit-web/cn";

import type { Work } from "../../link/types";
import { countsOf } from "../amounts";
import { useNow } from "../clock";
import { LINE, SECTION } from "../rows";
import { WorkRow } from "./WorkRow";

const MOST_ROWS = 6;

export function Background({ work }: { work: Work[] }) {
  const now = useNow(work.some(({ state }) => state === "working"));
  const scrolls = work.length > MOST_ROWS;

  return (
    <div className={cn(SECTION, "min-h-0")}>
      <div className={LINE}>
        <span className="flex-1 text-muted-foreground">Background</span>
        <span className="shrink-0">{countsOf(work)}</span>
      </div>
      <ul
        aria-label="Background"
        className={cn(scrolls && "h-52 overflow-y-auto overscroll-contain")}
      >
        {work.map((one) => (
          <WorkRow key={one.id} now={now} tipSide="left" work={one} />
        ))}
      </ul>
    </div>
  );
}
