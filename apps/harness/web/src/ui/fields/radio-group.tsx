import { Radio as RadioPrimitive } from "@base-ui/react/radio";
import { RadioGroup as RadioGroupPrimitive } from "@base-ui/react/radio-group";

import { cn } from "../cn";

const RADIO = [
  "relative inline-flex size-4 shrink-0 cursor-pointer items-center justify-center rounded-full",
  "border border-foreground/55 bg-background not-dark:bg-clip-padding shadow-xs/5 outline-none",
  "transition-shadow before:pointer-events-none before:absolute before:inset-0",
  "before:rounded-full",
  "not-data-disabled:not-data-checked:before:shadow-[0_1px_--theme(--color-black/4%)]",
  "focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-2",
  "focus-visible:outline-ring data-disabled:opacity-64 dark:not-data-checked:bg-input/32",
  "[[data-disabled],[data-checked]]:shadow-none",
].join(" ");

const INDICATOR = [
  "-inset-px absolute flex size-4 items-center justify-center rounded-full before:size-1.5",
  "before:rounded-full before:bg-primary-foreground data-unchecked:hidden data-checked:bg-primary",
  "in-[[data-slot=radio]:focus-visible]:inset-shadow-[0_0_0_3px_var(--background)]",
  "in-[[data-slot=radio]:focus-visible]:outline-2",
  "in-[[data-slot=radio]:focus-visible]:outline-solid",
  "in-[[data-slot=radio]:focus-visible]:-outline-offset-2",
  "in-[[data-slot=radio]:focus-visible]:outline-inherit",
].join(" ");

export function RadioGroup<Value>({ className, ...rest }: RadioGroupPrimitive.Props<Value>) {
  return (
    <RadioGroupPrimitive
      className={cn("flex flex-col gap-3", className)}
      data-slot="radio-group"
      {...rest}
    />
  );
}

export function Radio<Value>({ className, ...rest }: RadioPrimitive.Root.Props<Value>) {
  return (
    <RadioPrimitive.Root className={cn(RADIO, className)} data-slot="radio" {...rest}>
      <RadioPrimitive.Indicator className={INDICATOR} data-slot="radio-indicator" />
    </RadioPrimitive.Root>
  );
}
