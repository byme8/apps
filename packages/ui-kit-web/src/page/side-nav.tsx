import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { type ComponentProps, type ReactNode, useId } from "react";

import { cn } from "../cn";

const ITEM = [
  "flex h-8 w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left",
  "text-foreground/75 text-sm outline-none hover:bg-[var(--control-hover)] hover:text-foreground",
  "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
  "[&>svg]:size-4 [&>svg]:shrink-0 [&>svg]:text-muted-foreground",
].join(" ");

const CURRENT = [
  "aria-[current=page]:bg-popover aria-[current=page]:font-medium",
  "aria-[current=page]:text-foreground dark:aria-[current=page]:bg-accent",
  "not-dark:aria-[current=page]:not-focus-visible:ring-1",
  "not-dark:aria-[current=page]:not-focus-visible:ring-border",
  "not-dark:aria-[current=page]:not-focus-visible:ring-inset",
].join(" ");

export function SideHead({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn("flex shrink-0 flex-col gap-3 px-2 pt-4 pb-2", className)}
      data-slot="side-head"
      {...props}
    />
  );
}

export function SideBody({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn("flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-2", className)}
      data-slot="side-body"
      {...props}
    />
  );
}

export function SideFoot({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn("flex shrink-0 items-center gap-1 border-border border-t p-2", className)}
      data-slot="side-foot"
      {...props}
    />
  );
}

type NavGroupProps = { children: ReactNode; isTitleHidden?: boolean; title: string };

export function NavGroup({ children, isTitleHidden = false, title }: NavGroupProps) {
  const id = useId();
  const shown = "px-2.5 pb-1 font-medium text-muted-foreground text-xs";

  return (
    <nav aria-labelledby={id} className="flex flex-col gap-0.5" data-slot="nav-group">
      <p className={isTitleHidden ? "sr-only" : shown} id={id}>
        {title}
      </p>
      {children}
    </nav>
  );
}

type NavItemProps = useRender.ComponentProps<"a">;

export function NavItem({ children, className, render, ...props }: NavItemProps) {
  const own = {
    children:
      typeof children === "string" ? <span className="truncate">{children}</span> : children,
    className: cn(ITEM, CURRENT, className),
    "data-slot": "nav-item",
  };

  return useRender({ defaultTagName: "a", props: mergeProps<"a">(own, props), render });
}
