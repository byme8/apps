import { Input as Base } from "@base-ui/react/input";

import { cn } from "./cn";

const FRAME = [
  "relative inline-flex w-full rounded-lg border border-input bg-background text-foreground",
  "text-sm shadow-xs/5 ring-ring/24 transition-shadow not-dark:bg-clip-padding",
  "has-focus-visible:border-ring has-focus-visible:ring-[3px] has-aria-invalid:border-destructive",
  "has-[:disabled,:focus-visible,[aria-invalid=true]]:shadow-none has-disabled:opacity-64",
  "dark:bg-input/32",
];

const FIELD = [
  "h-7.5 w-full min-w-0 rounded-[inherit] bg-transparent px-[calc(--spacing(3)-1px)]",
  "leading-7.5 outline-none placeholder:text-muted-foreground",
].join(" ");

export function Input({ className, ...props }: Base.Props & { className?: string }) {
  return (
    <span className={cn(FRAME, className)} data-slot="input-control">
      <Base className={FIELD} data-slot="input" {...props} />
    </span>
  );
}
