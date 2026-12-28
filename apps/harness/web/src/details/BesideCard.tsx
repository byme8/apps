import { type ReactNode, useLayoutEffect, useRef } from "react";

import { measured, useCardPlace } from "./card";
import { DetailsCard } from "./DetailsCard";
import { TAKEN } from "./place";

export function BesideCard({ children }: { children: ReactNode }) {
  const area = useRef<HTMLDivElement>(null);
  const place = useCardPlace();

  useLayoutEffect(() => {
    const now = area.current;

    if (!now) {
      return undefined;
    }

    const measure = (): void => measured(now.clientWidth);
    const watch = new ResizeObserver(measure);

    measure();
    watch.observe(now);

    return () => watch.disconnect();
  }, []);

  return (
    <div className="relative flex min-h-0 flex-1 flex-col" ref={area}>
      <div
        className="flex min-h-0 flex-1 flex-col"
        inert={place === "over"}
        style={{ paddingRight: place === "beside" ? TAKEN : 0 }}
      >
        {children}
      </div>
      <DetailsCard />
    </div>
  );
}
