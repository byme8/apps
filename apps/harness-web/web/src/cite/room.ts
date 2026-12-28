import { type RefObject, useLayoutEffect, useState } from "react";

const LEAST = 64;

export function useStackHeight(stack: RefObject<HTMLElement | null>): number {
  const [height, setHeight] = useState(LEAST);

  useLayoutEffect(() => {
    const conversation = document.querySelector<HTMLElement>('[data-testid="conversation"]');
    const own = stack.current;

    if (!conversation || !own) {
      return undefined;
    }

    const measure = (): void => {
      const shared = conversation.clientHeight + own.clientHeight;

      setHeight((last) => {
        const now = Math.max(LEAST, Math.floor(shared / 2));

        return Math.abs(now - last) > 1 ? now : last;
      });
    };

    const watch = new ResizeObserver(measure);

    measure();
    watch.observe(conversation);

    return () => watch.disconnect();
  }, [stack]);

  return height;
}
