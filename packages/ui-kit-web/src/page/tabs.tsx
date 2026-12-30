import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import type { ReactNode } from "react";

import { cn } from "../cn";

const TAB = [
  "relative -mb-px inline-flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-t-md",
  "border-transparent border-b-2 px-3 font-medium text-muted-foreground text-sm outline-none",
  "hover:text-foreground focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
  "aria-[current=page]:border-primary aria-[current=page]:text-foreground",
].join(" ");

export function Tabs({ children, label }: { children: ReactNode; label: string }) {
  return (
    <nav
      aria-label={label}
      className="flex flex-wrap gap-1 border-border border-b"
      data-slot="tabs"
    >
      {children}
    </nav>
  );
}

type TabProps = useRender.ComponentProps<"a"> & { count?: number | string };

export function Tab({ children, className, count, render, ...props }: TabProps) {
  const own = {
    children: (
      <>
        {children}
        {count !== undefined && (
          <span className="rounded-full bg-muted px-1.5 font-normal text-muted-foreground text-xs">
            {count}
          </span>
        )}
      </>
    ),
    className: cn(TAB, className),
    "data-slot": "tab",
  };

  return useRender({ defaultTagName: "a", props: mergeProps<"a">(own, props), render });
}
