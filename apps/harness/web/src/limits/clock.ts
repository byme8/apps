import { useSyncExternalStore } from "react";

import { useSeen } from "../link/store";

const MINUTE = 60_000;
const PAST_THE_MINUTE = 100;

let now = Date.now();

function follow(tell: () => void): () => void {
  let next: ReturnType<typeof setTimeout> | undefined;

  const read = (): void => {
    now = Date.now();
    clearTimeout(next);
    next = setTimeout(read, MINUTE - (now % MINUTE) + PAST_THE_MINUTE);
    tell();
  };

  const release = useSeen.subscribe((seen, before) => {
    if (seen.limits !== before.limits) {
      read();
    }
  });

  read();

  return () => {
    clearTimeout(next);
    release();
  };
}

const lastRead = (): number => now;

export function useNow(): number {
  return useSyncExternalStore(follow, lastRead, lastRead);
}
