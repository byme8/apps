import { Toggle as TogglePrimitive } from "@base-ui/react/toggle";

import { cn } from "../cn";

const SEGMENT = [
  "relative inline-flex h-6 min-w-0 shrink-0 cursor-pointer select-none items-center",
  "justify-center whitespace-nowrap rounded-md border border-transparent px-2.5 font-medium",
  "text-muted-foreground text-xs outline-none transition-colors hover:bg-background/55",
  "hover:text-foreground focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
  "focus-visible:ring-offset-1 focus-visible:ring-offset-background data-pressed:bg-background",
  "data-pressed:text-foreground data-pressed:shadow-xs/10 dark:hover:bg-input/32",
  "dark:data-pressed:bg-input/72",
].join(" ");

export function Toggle<Value extends string>({
  className,
  ...rest
}: TogglePrimitive.Props<Value> & { className?: string }) {
  return <TogglePrimitive<Value> className={cn(SEGMENT, className)} data-slot="toggle" {...rest} />;
}
