import { Tooltip } from "@base-ui/react/tooltip";

import type { LimitWindow } from "../link/types";
import { evenOf } from "./pace";
import { useTick } from "./tick";
import { leftOf, linesOf, spokenOf } from "./words";

const BAR = [
  "relative h-6 cursor-default rounded-full outline-none focus-visible:ring-2",
  "focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

const POPUP = [
  "origin-(--transform-origin) rounded-lg border border-border bg-popover p-4",
  "text-popover-foreground outline-none transition-[scale,opacity] duration-100",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
  "data-ending-style:scale-98 data-starting-style:scale-98",
  "data-ending-style:opacity-0 data-starting-style:opacity-0 motion-reduce:transition-none",
].join(" ");

const LINES = "flex flex-col gap-1 not-first:border-border/60 not-first:border-t not-first:pt-2.5";

type BarProps = { colour: string; now: number; plan: string | null; window: LimitWindow };

function Line({ name, value }: { name: string; value: string }) {
  return (
    <div className="grid grid-cols-[4.5rem_minmax(0,1fr)] gap-x-3">
      <dt className="text-muted-foreground">{name}</dt>
      <dd className="wrap-anywhere min-w-0 tabular-nums">{value}</dd>
    </div>
  );
}

function Details({ now, plan, window }: Omit<BarProps, "colour">) {
  return (
    <div className="flex w-72 max-w-[calc(100vw-3rem)] flex-col gap-2.5 text-xs">
      {plan !== null && (
        <dl className={LINES}>
          <Line name="Plan" value={plan} />
        </dl>
      )}
      <dl className={LINES}>
        {linesOf(window, now).map(([name, value]) => (
          <Line key={name} name={name} value={value} />
        ))}
      </dl>
    </div>
  );
}

function Drawn({ colour, now, window }: Omit<BarProps, "plan">) {
  const left = leftOf(window);
  const [bar, tick] = useTick(evenOf(window, now));

  return (
    <div className="absolute inset-0" ref={bar}>
      <div className="absolute inset-0" style={tick?.gap}>
        <div className="absolute inset-x-0 inset-y-1.5 rounded-full bg-muted" />
        {left > 0 && (
          <div
            className="absolute inset-y-1.5 left-0 rounded-full"
            data-testid="usage-left"
            style={{ width: `${left}%`, backgroundColor: colour }}
          />
        )}
      </div>
      {tick && (
        <span
          className="absolute inset-y-1 w-0.5 -translate-x-1/2 rounded-full bg-foreground"
          data-testid="usage-even"
          style={tick.line}
        />
      )}
    </div>
  );
}

export function Bar({ colour, now, plan, window }: BarProps) {
  return (
    <Tooltip.Root>
      <Tooltip.Trigger
        closeOnClick={false}
        delay={300}
        render={<div aria-label={spokenOf(window, now)} className={BAR} role="img" tabIndex={0} />}
      >
        <Drawn colour={colour} now={now} window={window} />
      </Tooltip.Trigger>
      <Tooltip.Portal aria-hidden="true">
        <Tooltip.Positioner className="z-[130]" collisionPadding={8} side="top" sideOffset={6}>
          <Tooltip.Popup className={POPUP} data-slot="usage-popup">
            <Details now={now} plan={plan} window={window} />
          </Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}
