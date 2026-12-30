import { type RefObject, useEffect, useRef, useState } from "react";

export function useOverflow<T extends HTMLElement>(): [RefObject<T | null>, boolean] {
  const box = useRef<T>(null);
  const [isTooWide, setTooWide] = useState(false);

  useEffect(() => {
    const { current } = box;

    if (!current) {
      return undefined;
    }

    const measured = new ResizeObserver(() => {
      setTooWide(current.scrollWidth > current.clientWidth);
    });

    measured.observe(current);

    for (const child of current.children) {
      measured.observe(child);
    }

    return () => measured.disconnect();
  }, []);

  return [box, isTooWide];
}
