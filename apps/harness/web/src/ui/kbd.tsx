import type { ComponentProps } from "react";

import { cn } from "./cn";

const KEY = [
  "pointer-events-none inline-flex h-5 min-w-5 select-none items-center justify-center gap-1",
  "rounded bg-foreground/[0.07] px-1 font-medium font-sans text-muted-foreground text-xs",
].join(" ");

export function Kbd({ className, ...props }: ComponentProps<"kbd">) {
  return <kbd className={cn(KEY, className)} data-slot="kbd" {...props} />;
}
