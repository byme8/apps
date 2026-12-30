import { focusOn } from "@nobs/ui-kit-web/place";
import { type ReactNode, useEffect, useRef } from "react";

import { useScope } from "../link/store";
import { followKeysOf } from "./keys";

export function RunView({ children }: { children: ReactNode }) {
  const view = useRef<HTMLDivElement>(null);
  const id = useScope()?.subAgent;

  useEffect(() => (view.current ? followKeysOf(view.current) : undefined), []);

  useEffect(() => {
    focusOn(view.current);
  }, [id]);

  return (
    <div
      aria-label="Sub-agent"
      className="flex min-h-0 flex-1 flex-col outline-none"
      data-home=""
      ref={view}
      role="region"
      tabIndex={-1}
    >
      {children}
    </div>
  );
}
