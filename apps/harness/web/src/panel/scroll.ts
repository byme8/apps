import { type RefObject, useLayoutEffect, useRef } from "react";

const places = new Map<number, { top: number; left: number }>();

export function useKeptScroll(
  content: RefObject<HTMLElement | null>,
  step: number,
  isDrawn: boolean,
): () => void {
  const restored = useRef<number | null>(null);

  useLayoutEffect(() => {
    const view = content.current;

    restored.current = isDrawn ? step : null;

    if (view && isDrawn) {
      const { top, left } = places.get(step) ?? { top: 0, left: 0 };

      view.scrollTop = top;
      view.scrollLeft = left;
    }
  }, [content, isDrawn, step]);

  return () => {
    const view = content.current;

    if (view && restored.current === step) {
      places.set(step, { top: view.scrollTop, left: view.scrollLeft });
    }
  };
}
