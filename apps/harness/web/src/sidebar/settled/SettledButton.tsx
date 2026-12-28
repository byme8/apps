import { CircleCheckIcon } from "lucide-react";

import { intend, useSeen } from "../../link/store";

const BUTTON = [
  "flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left outline-none",
  "hover:bg-[var(--control-hover)] focus-visible:ring-2 focus-visible:ring-ring",
  "focus-visible:ring-inset",
].join(" ");

export function settledName(count: number): string {
  if (count === 0) {
    return "Settled, no threads";
  }

  return count === 1 ? "Settled, 1 thread" : `Settled, ${count} threads`;
}

export function SettledButton() {
  const count = useSeen(({ finding }) => finding.settled);

  return (
    <div className="shrink-0 px-2 py-1">
      <button
        aria-label={settledName(count)}
        className={BUTTON}
        onClick={() => intend({ kind: "showSettled", isShown: true })}
        type="button"
      >
        <CircleCheckIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
        <span className="min-w-0 flex-1 truncate font-medium text-foreground/90 text-sm">
          Settled
        </span>
        {count > 0 && <span className="text-muted-foreground text-small">{count}</span>}
      </button>
    </div>
  );
}
