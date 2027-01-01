import type { ReactNode } from "react";

import type { PageZoom } from "./zooming";

type ZoomedProps = { zoom: PageZoom; refits?: boolean; children: ReactNode };

export function Zoomed({ zoom, refits = false, children }: ZoomedProps) {
  const { level, scroller, content } = zoom;
  const isLarger = level > 1;
  const part = `${String(100 / level)}%`;

  return (
    <div className="absolute inset-0 overflow-x-auto overflow-y-hidden" ref={scroller}>
      <div
        className="relative h-full overflow-hidden"
        ref={content}
        style={{ width: refits ? "100%" : `${String(level * 100)}%` }}
      >
        <div
          className="absolute top-0 left-0 origin-top-left"
          style={{
            width: part,
            height: part,
            transform: isLarger ? `scale(${String(level)})` : undefined,
          }}
        >
          {children}
        </div>
      </div>
    </div>
  );
}
