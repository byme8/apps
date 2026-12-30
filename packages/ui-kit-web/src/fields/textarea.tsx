import type { ComponentProps } from "react";

import { cn } from "../cn";

const FRAME = [
  "relative inline-flex w-full rounded-lg border border-input bg-background text-foreground",
  "text-sm shadow-xs/5 ring-ring/24 transition-shadow not-dark:bg-clip-padding dark:bg-input/32",
  "has-focus-visible:border-ring has-focus-visible:shadow-none has-focus-visible:ring-[3px]",
  "has-aria-invalid:border-destructive",
  "has-focus-visible:ring-inset has-[:disabled,[aria-disabled=true]]:opacity-64",
].join(" ");

const FIELD = [
  "field-sizing-content max-h-[calc(6lh+0.625rem)] w-full resize-none rounded-[inherit]",
  "bg-transparent px-[calc(--spacing(3)-1px)] py-[calc(--spacing(1)-1px)] outline-none",
  "wrap-anywhere placeholder:text-muted-foreground",
].join(" ");

export function Textarea({ className, ...props }: ComponentProps<"textarea">) {
  return (
    <span className={cn(FRAME, className)} data-slot="textarea-control">
      <textarea className={FIELD} data-slot="textarea" dir="auto" rows={1} {...props} />
    </span>
  );
}
