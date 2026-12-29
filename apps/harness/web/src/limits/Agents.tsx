import type { AgentLimits, LimitWindow } from "../link/types";
import { Bar } from "./Bar";
import { PaceIcon } from "./PaceIcon";
import { paceOf } from "./pace";
import { resetsIn } from "./time";
import { CHECKING, leftOf } from "./words";

const CARD = [
  "grid items-center gap-x-6 gap-y-3 rounded-lg border border-border/60 p-4",
  "sm:grid-cols-[11rem_minmax(0,1fr)]",
].join(" ");

const RESET = "whitespace-nowrap text-right text-muted-foreground text-xs tabular-nums";

type CardProps = { colour: string; now: number; plan: string | null; window: LimitWindow };

function Card({ colour, now, plan, window }: CardProps) {
  const pace = paceOf(window, now);

  return (
    <li className={CARD}>
      <div className="flex min-w-0 flex-col gap-1">
        <span className="wrap-anywhere font-medium text-sm">{window.label}</span>
        <span className="flex items-baseline gap-2">
          <span className="font-semibold text-3xl tabular-nums">{`${leftOf(window)}%`}</span>
          <span className="inline-flex items-center gap-2 text-muted-foreground text-sm">
            <span>left</span>
            {pace && <PaceIcon pace={pace} />}
          </span>
        </span>
      </div>
      <div className="grid min-w-0 grid-cols-[minmax(0,1fr)_7rem] items-center gap-x-4">
        <Bar colour={colour} now={now} plan={plan} window={window} />
        <span className={RESET}>{resetsIn(window, now)}</span>
      </div>
    </li>
  );
}

function Heading({ agent: { colour, icon, name } }: { agent: AgentLimits }) {
  return (
    <h2 className="flex items-center gap-2 font-medium text-sm">
      {icon && (
        <span aria-hidden className="inline-flex size-5 shrink-0 items-center justify-center">
          <svg className="size-4" fill={colour} viewBox={icon.viewBox}>
            <path d={icon.path} />
          </svg>
        </span>
      )}
      {name}
    </h2>
  );
}

export function Agent({ agent, now }: { agent: AgentLimits; now: number }) {
  const { colour, name, reading } = agent;

  return (
    <section aria-label={name} className="flex flex-col gap-3">
      <Heading agent={agent} />
      {reading?.windows ? (
        <ul className="flex flex-col gap-3">
          {reading.windows.map((window) => (
            <Card colour={colour} key={window.id} now={now} plan={reading.plan} window={window} />
          ))}
        </ul>
      ) : (
        <p className="text-muted-foreground text-sm">{CHECKING}</p>
      )}
    </section>
  );
}
