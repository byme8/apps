import { useEffect, useState } from "react";

const TICK_MS = 1_000;

export function useNow(isRunning: boolean): number {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    if (!isRunning) {
      return undefined;
    }

    const clock = setInterval(() => setNow(Date.now()), TICK_MS);

    return () => clearInterval(clock);
  }, [isRunning]);

  return now;
}
