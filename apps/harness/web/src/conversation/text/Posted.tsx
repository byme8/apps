import { useSyncExternalStore } from "react";

import { momentOf } from "../../limits/time";

const LOOK_AGAIN_MS = 60_000;
const FULL = { dateStyle: "full", timeStyle: "medium" } as const;

function eachMinute(look: () => void): () => void {
  const clock = setInterval(look, LOOK_AGAIN_MS);

  return () => clearInterval(clock);
}

export function Posted({ at }: { at: number }) {
  const shown = useSyncExternalStore(eachMinute, () => momentOf(at, Date.now()));
  const then = new Date(at);

  return (
    <time
      className="px-1 text-muted-foreground text-small tabular-nums"
      dateTime={then.toISOString()}
      title={then.toLocaleString([], FULL)}
    >
      {shown}
    </time>
  );
}
