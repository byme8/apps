import type { ReactNode } from "react";

const NOTE =
  "readable rounded-card border border-border px-3 py-2 text-muted-foreground text-small";

export function Missing({ children }: { children: ReactNode }) {
  return <p className={NOTE}>{children}</p>;
}
