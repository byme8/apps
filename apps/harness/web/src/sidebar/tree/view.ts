import { type RefObject, useEffect, useState } from "react";

const AHEAD = 600;
const STEP = 200;

export type View = readonly [from: number, to: number];

function viewAt(top: number): View {
  const start = Math.floor(top / STEP) * STEP;

  return [start - AHEAD, start + STEP + window.innerHeight + AHEAD];
}

export function useView(tree: RefObject<HTMLElement | null>): { view: View; look: () => void } {
  const [view, setView] = useState(() => viewAt(0));

  const [look] = useState(() => (): void => {
    const now = viewAt(tree.current?.scrollTop ?? 0);

    setView((before) => (before[0] === now[0] && before[1] === now[1] ? before : now));
  });

  useEffect(() => {
    window.addEventListener("resize", look);

    return () => window.removeEventListener("resize", look);
  }, [look]);

  return { view, look };
}
