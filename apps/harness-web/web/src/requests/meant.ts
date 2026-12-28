import { type RefObject, useEffect, useRef } from "react";

type Click = { detail: number; timeStamp: number };

export const SOONEST_ANSWER_MS = 300;

export function isMeant({ detail, timeStamp }: Click, shownAt: number | null): boolean {
  if (detail === 0) {
    return true;
  }

  return detail === 1 && shownAt !== null && timeStamp - shownAt >= SOONEST_ANSWER_MS;
}

export function useShownAt(): RefObject<number | null> {
  const shownAt = useRef<number | null>(null);

  useEffect(() => {
    const drawn = requestAnimationFrame(() => {
      shownAt.current = performance.now();
    });

    return () => cancelAnimationFrame(drawn);
  }, []);

  return shownAt;
}
