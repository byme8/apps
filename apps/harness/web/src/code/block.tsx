import { type RefObject, startTransition, useEffect, useState } from "react";

import type { Span } from "./spans";

export const LINES_OF_A_BLOCK = 200;

export function Line({ line, spans }: { line: string; spans: Span[] | undefined }) {
  if (!spans) {
    return line;
  }

  return spans.map(({ text, color }, at) =>
    color ? (
      <span key={at} style={{ color }}>
        {text}
      </span>
    ) : (
      text
    ),
  );
}

export function useWasSeen(block: RefObject<HTMLElement | null>, isOnly: boolean): boolean {
  const [wasSeen, setWasSeen] = useState(isOnly);

  useEffect(() => {
    const element = block.current;

    const look = (event: Event): void => {
      if (event instanceof ContentVisibilityAutoStateChangeEvent && !event.skipped) {
        startTransition(() => setWasSeen(true));
      }
    };

    element?.addEventListener("contentvisibilityautostatechange", look);

    return () => element?.removeEventListener("contentvisibilityautostatechange", look);
  }, [block]);

  return wasSeen || isOnly;
}
