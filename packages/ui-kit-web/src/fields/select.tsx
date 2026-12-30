import { Select as SelectPrimitive } from "@base-ui/react/select";
import { ChevronDownIcon, ChevronUpIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "../cn";

const TRIGGER = [
  "relative inline-flex min-h-7 min-w-36 cursor-pointer select-none items-center justify-between",
  "gap-1.5 rounded-lg border border-input bg-background px-[calc(--spacing(2.5)-1px)] text-left",
  "text-foreground text-sm shadow-xs/5 outline-none ring-ring/24 not-dark:bg-clip-padding",
  "transition-[color,box-shadow,background-color] before:pointer-events-none before:absolute",
  "before:inset-0 before:rounded-[calc(var(--radius-lg)-1px)]",
  "not-data-disabled:not-data-pressed:before:shadow-[0_1px_--theme(--color-black/4%)]",
  "focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-inset",
  "data-disabled:pointer-events-none data-disabled:opacity-64 dark:bg-input/32",
  "dark:not-data-disabled:not-data-pressed:before:shadow-[0_-1px_--theme(--color-white/6%)]",
  "focus-visible:before:shadow-none dark:focus-visible:before:shadow-none",
  "aria-invalid:border-destructive [&_svg]:pointer-events-none [&_svg]:shrink-0",
  "[[data-disabled],:focus-visible,[data-pressed]]:shadow-none",
].join(" ");

const ARROW = [
  "z-50 flex h-6 w-full cursor-default items-center justify-center before:pointer-events-none",
  "before:absolute before:inset-x-px before:h-[200%] before:from-50% before:from-popover",
].join(" ");

const UP = [
  "top-0 before:top-px before:rounded-t-[calc(var(--radius-lg)-1px)] before:bg-linear-to-b",
].join(" ");

const DOWN = [
  "bottom-0 before:bottom-px before:rounded-b-[calc(var(--radius-lg)-1px)]",
  "before:bg-linear-to-t",
].join(" ");

const POPUP = [
  "relative h-full min-w-(--anchor-width) rounded-lg border border-border bg-popover",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

const ITEM = [
  "flex min-h-7 cursor-pointer items-center rounded-sm px-2 py-1 text-sm outline-none",
  "in-data-[side=none]:min-w-[calc(var(--anchor-width)+1.25rem)] data-selected:bg-foreground/8",
  "data-disabled:pointer-events-none data-disabled:opacity-64 data-highlighted:bg-accent",
  "data-highlighted:text-accent-foreground",
].join(" ");

export const Select = SelectPrimitive.Root;

export function SelectTrigger({ className, children, ...rest }: SelectPrimitive.Trigger.Props) {
  return (
    <SelectPrimitive.Trigger
      className={cn(TRIGGER, className)}
      data-slot="select-trigger"
      {...rest}
    >
      <span className="min-w-0 flex-1 truncate">{children}</span>
      <SelectPrimitive.Icon data-slot="select-icon">
        <ChevronDownIcon className="-me-1 size-3.5 opacity-70" />
      </SelectPrimitive.Icon>
    </SelectPrimitive.Trigger>
  );
}

export function SelectPopup({ label, children }: { label: string; children: ReactNode }) {
  return (
    <SelectPrimitive.Portal>
      <SelectPrimitive.Positioner className="z-[130] select-none" sideOffset={4}>
        <SelectPrimitive.Popup
          className="origin-(--transform-origin) rounded-lg text-foreground outline-none"
          data-slot="select-popup"
        >
          <SelectPrimitive.ScrollUpArrow className={cn(ARROW, UP)}>
            <ChevronUpIcon className="relative size-4" />
          </SelectPrimitive.ScrollUpArrow>
          <div className={POPUP}>
            <SelectPrimitive.List
              aria-label={label}
              className="max-h-(--available-height) overflow-y-auto p-1"
              data-slot="select-list"
            >
              {children}
            </SelectPrimitive.List>
          </div>
          <SelectPrimitive.ScrollDownArrow className={cn(ARROW, DOWN)}>
            <ChevronDownIcon className="relative size-4" />
          </SelectPrimitive.ScrollDownArrow>
        </SelectPrimitive.Popup>
      </SelectPrimitive.Positioner>
    </SelectPrimitive.Portal>
  );
}

export function SelectItem({ className, children, ...rest }: SelectPrimitive.Item.Props) {
  return (
    <SelectPrimitive.Item className={cn(ITEM, className)} data-slot="select-item" {...rest}>
      <SelectPrimitive.ItemText className="min-w-0 flex-1" data-slot="select-item-text">
        {children}
      </SelectPrimitive.ItemText>
    </SelectPrimitive.Item>
  );
}

export function SelectSeparator() {
  return (
    <SelectPrimitive.Separator className="mx-2 my-1 h-px bg-border" data-slot="select-separator" />
  );
}
