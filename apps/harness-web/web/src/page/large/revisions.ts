import { useEffect, useLayoutEffect, useRef, useState } from "react";

export type Revisions = { shown: string; next: string | null };

const LONGEST_LOAD_MS = 3_000;

export function revisionsOf(shown: string, address: string): Revisions {
  return { shown, next: shown === address ? null : address };
}

export function useRevisions(address: string): [Revisions, (ready: string) => void] {
  const [shown, setShown] = useState(address);
  const revisions = revisionsOf(shown, address);
  const latest = useRef(address);
  const { next } = revisions;

  useLayoutEffect(() => {
    latest.current = address;
  }, [address]);

  useEffect(() => {
    if (next === null) {
      return undefined;
    }

    const late = setTimeout(() => setShown(next), LONGEST_LOAD_MS);

    return () => clearTimeout(late);
  }, [next]);

  const reveal = (ready: string): void => {
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        if (latest.current === ready) {
          setShown(ready);
        }
      }),
    );
  };

  return [revisions, reveal];
}
