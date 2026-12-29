import { type CSSProperties, useLayoutEffect, useState } from "react";

const LEAST = 6;

type Tick = { gap: CSSProperties; line: CSSProperties };

function stylesOf(even: number): Tick {
  const at = `clamp(3px, ${even}%, calc(100% - 3px))`;
  const left = `calc(${at} - 3px)`;
  const right = `calc(${at} + 3px)`;
  const near = "-1px";
  const far = "calc(100% + 1px)";

  const corners = [
    [near, near],
    [left, near],
    [left, far],
    [right, far],
    [right, near],
    [far, near],
    [far, far],
    [near, far],
  ];

  const path = corners.map((corner) => corner.join(" ")).join(", ");

  return { gap: { clipPath: `polygon(${path})` }, line: { left: at } };
}

export function useTick(even: number | null) {
  const [bar, setBar] = useState<HTMLElement | null>(null);
  const [hasRoom, setHasRoom] = useState(false);

  useLayoutEffect(() => {
    if (!bar) {
      return undefined;
    }

    const measure = (): void => setHasRoom(bar.getBoundingClientRect().width >= LEAST);
    const watch = new ResizeObserver(measure);

    measure();
    watch.observe(bar);

    return () => watch.disconnect();
  }, [bar]);

  return [setBar, hasRoom && even !== null ? stylesOf(even) : null] as const;
}
