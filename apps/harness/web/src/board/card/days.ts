import { useSyncExternalStore } from "react";

import { eachMinute } from "../../sidebar/age";

const DAY = 24 * 60 * 60_000;

function daysSince(used: number): string | null {
  const days = used === 0 ? 0 : Math.floor((Date.now() - used) / DAY);

  if (days < 1) {
    return null;
  }

  return days === 1 ? "1 day" : `${days} days`;
}

export function useDays(used: number): string | null {
  const days = (): string | null => daysSince(used);

  return useSyncExternalStore(eachMinute, days, days);
}
