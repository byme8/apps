import { Button } from "@nobs/ui-kit-web/button";
import { ChevronLeftIcon } from "lucide-react";

import { contextTold, lasted, secondsOf, short } from "../details/amounts";
import { useNow } from "../details/clock";
import { Sign } from "../details/Sign";
import { useSeen } from "../link/store";
import type { RunState, SubAgent } from "../link/types";
import { backToThread } from "./showing";

const HEAD = "flex h-12 w-full shrink-0 items-center gap-2 border-border border-b pr-5 pl-3";

const WORDS: Record<RunState, string> = {
  working: "Working",
  done: "Done",
  failed: "Failed",
  stopped: "Stopped",
  ended: "Ended",
};

function aboutOf(agent: SubAgent, now: number): string {
  const { state, context, about } = agent;
  const tokens = context === null ? null : `${short(context)} tokens`;

  return [WORDS[state], lasted(secondsOf(agent, now)), tokens, about]
    .filter((part) => part !== null)
    .join(" · ");
}

function About({ agent }: { agent: SubAgent }) {
  const { name, state, context } = agent;
  const now = useNow(state === "working");

  return (
    <>
      <Sign state={state} />
      <div className="flex min-w-0 flex-1 flex-col items-start">
        <h2
          className="max-w-full truncate font-medium text-[length:var(--text-reading)] leading-5"
          data-tip={name}
          data-tip-side="bottom"
        >
          {name}
        </h2>
        <p
          className="max-w-full truncate text-muted-foreground text-small"
          data-tip={context === null ? undefined : contextTold(context)}
          data-tip-side="bottom"
        >
          {aboutOf(agent, now)}
        </p>
      </div>
    </>
  );
}

export function RunHead() {
  const id = useSeen(({ scope }) => scope?.subAgent);
  const agent = useSeen(({ details }) => details?.subAgents.find((one) => one.id === id));

  return (
    <div className={HEAD}>
      <Button
        aria-label="Back to the thread"
        data-tip="Back to the thread (Escape)"
        data-tip-side="bottom"
        onClick={() => backToThread()}
        size="icon-sm"
        variant="ghost-muted"
      >
        <ChevronLeftIcon />
      </Button>
      {agent && <About agent={agent} />}
    </div>
  );
}
