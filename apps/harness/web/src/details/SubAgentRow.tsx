import { cn } from "@nobs/ui-kit-web/cn";

import { useSeen } from "../link/store";
import type { SubAgent } from "../link/types";
import { showSubAgent } from "../sub-agent/showing";
import { contextTold, lasted, secondsOf, short, spoken } from "./amounts";
import { NAME, PRESSED, ROW } from "./rows";
import { Sign } from "./Sign";

function told(...parts: (string | null)[]): string[] {
  return parts.filter((part) => part !== null);
}

export function SubAgentRow({ agent, now }: { agent: SubAgent; now: number }) {
  const { id, name, about, state, context, doing } = agent;
  const isOpen = useSeen(({ scope }) => scope?.subAgent === id);
  const seconds = secondsOf(agent, now);
  const tokens = context === null ? null : contextTold(context);

  return (
    <li>
      <button
        aria-current={isOpen || undefined}
        aria-label={told(name, state, spoken(seconds), tokens).join(", ")}
        className={cn(ROW, PRESSED, isOpen && "bg-accent")}
        data-sub-agent=""
        data-tip={told(name, about, doing, tokens).join("\n")}
        data-tip-side="left"
        onClick={() => showSubAgent(id)}
        type="button"
      >
        <Sign state={state} />
        <span className={NAME}>{name}</span>
        <span className="flex shrink-0 gap-1 font-normal text-muted-foreground text-small">
          <span className="w-12 text-right tabular-nums">{lasted(seconds)}</span>
          <span className="w-8 text-right tabular-nums">{context !== null && short(context)}</span>
        </span>
      </button>
    </li>
  );
}
