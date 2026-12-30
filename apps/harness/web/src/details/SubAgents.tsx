import { cn } from "@nobs/ui-kit-web/cn";
import type { KeyboardEvent } from "react";

import type { SubAgent } from "../link/types";
import { countsOf } from "./amounts";
import { useNow } from "./clock";
import { LINE, SECTION } from "./rows";
import { SubAgentRow } from "./SubAgentRow";

const MOST_ROWS = 6;
const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };

function walk(event: KeyboardEvent<HTMLElement>): void {
  const step = STEPS[event.key];
  const rows = [...event.currentTarget.querySelectorAll<HTMLElement>("[data-sub-agent]")];
  const at = rows.findIndex((row) => row === document.activeElement);

  if (step !== undefined && at >= 0) {
    event.preventDefault();
    rows[at + step]?.focus();
  }
}

export function SubAgents({ agents }: { agents: SubAgent[] }) {
  const now = useNow(agents.some(({ state }) => state === "working"));
  const scrolls = agents.length > MOST_ROWS;

  return (
    <div className={cn(SECTION, "min-h-0")}>
      <div className={LINE}>
        <span className="flex-1 text-muted-foreground">Sub-agents</span>
        <span className="shrink-0">{countsOf(agents)}</span>
      </div>
      <ul
        aria-label="Sub-agents"
        className={cn(scrolls && "h-52 overflow-y-auto overscroll-contain")}
        onKeyDown={walk}
      >
        {agents.map((agent) => (
          <SubAgentRow agent={agent} key={agent.id} now={now} />
        ))}
      </ul>
    </div>
  );
}
