import { Checkbox as CheckboxPrimitive } from "@base-ui/react/checkbox";
import { CheckIcon } from "lucide-react";

import { cn } from "../cn";

const ROOT = [
  "relative inline-flex size-4 shrink-0 cursor-pointer items-center justify-center",
  "rounded-[.25rem] border border-foreground/55 bg-background shadow-xs/5 outline-none",
  "transition-shadow not-dark:bg-clip-padding focus-visible:outline-2 focus-visible:outline-solid",
  "focus-visible:-outline-offset-2 focus-visible:outline-ring data-disabled:opacity-64",
  "dark:not-data-checked:bg-input/32 [[data-disabled],[data-checked]]:shadow-none",
].join(" ");

const INDICATOR = [
  "-inset-px absolute flex items-center justify-center rounded-[.25rem] text-primary-foreground",
  "data-unchecked:hidden data-checked:bg-primary",
  "in-[[data-slot=checkbox]:focus-visible]:inset-shadow-[0_0_0_3px_var(--background)]",
  "in-[[data-slot=checkbox]:focus-visible]:outline-2",
  "in-[[data-slot=checkbox]:focus-visible]:outline-solid",
  "in-[[data-slot=checkbox]:focus-visible]:-outline-offset-2",
  "in-[[data-slot=checkbox]:focus-visible]:outline-inherit",
].join(" ");

type CheckboxProps = CheckboxPrimitive.Root.Props & { className?: string };

export function Checkbox({ className, ...props }: CheckboxProps) {
  return (
    <CheckboxPrimitive.Root className={cn(ROOT, className)} data-slot="checkbox" {...props}>
      <CheckboxPrimitive.Indicator className={INDICATOR} data-slot="checkbox-indicator">
        <CheckIcon aria-hidden className="size-3 stroke-3" />
      </CheckboxPrimitive.Indicator>
    </CheckboxPrimitive.Root>
  );
}
