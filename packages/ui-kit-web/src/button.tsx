import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "./cn";

const BASE = [
  "[--control-icon-color:currentColor] [&_svg]:-mx-0.5 relative inline-flex shrink-0",
  "cursor-pointer items-center justify-center gap-2 whitespace-nowrap",
  "rounded-[var(--control-radius)] border font-medium text-base outline-none",
  "transition-[box-shadow,scale] [&:is(:hover,:active):not(:disabled)]:will-change-[scale]",
  "[&:active:not([aria-haspopup],:disabled)]:scale-[0.97] before:pointer-events-none",
  "before:absolute before:inset-0 before:rounded-[calc(var(--control-radius)-1px)]",
  "pointer-coarse:after:absolute",
  "pointer-coarse:after:size-full pointer-coarse:after:min-h-11 pointer-coarse:after:min-w-11",
  "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
  "focus-visible:ring-offset-1 focus-visible:ring-offset-background",
  "[&:disabled:not([data-tip])]:pointer-events-none disabled:cursor-default",
  "disabled:opacity-64 aria-disabled:cursor-not-allowed aria-disabled:opacity-64 sm:text-sm",
  "[&_svg:not([class*='text-'])]:text-[var(--control-icon-color)]",
  "[&_svg:not([class*='size-'])]:size-4.5 sm:[&_svg:not([class*='size-'])]:size-4",
  "[&_svg]:pointer-events-none [&_svg]:shrink-0",
];

const DEFAULT = [
  "not-disabled:inset-shadow-[0_1px_--theme(--color-white/16%)] border-primary bg-primary",
  "text-primary-foreground shadow-primary/24 shadow-xs focus-visible:ring-primary-foreground",
  "focus-visible:ring-offset-ring",
  "[:active,[data-pressed]]:inset-shadow-[0_1px_--theme(--color-black/8%)]",
  "[:disabled,:active,[data-pressed]]:shadow-none",
  "[:hover:not(:disabled),[data-pressed]]:bg-primary/90",
];

const GHOST = [
  "[--control-icon-color:var(--contrast-muted-foreground)] border-transparent text-foreground",
  "data-pressed:bg-accent [:hover:not(:disabled),[data-pressed]]:bg-accent",
];

const GHOST_MUTED = [
  "border-transparent text-muted-foreground [:hover:not(:disabled)]:text-foreground",
  "data-pressed:bg-accent data-popup-open:bg-accent",
  "[:hover:not(:disabled),[data-pressed]]:bg-accent",
];

const DESTRUCTIVE = [
  "not-disabled:inset-shadow-[0_1px_--theme(--color-white/16%)] border-destructive bg-destructive",
  "text-white shadow-destructive/24 shadow-xs focus-visible:ring-white",
  "focus-visible:ring-offset-ring [:active,[data-pressed]]:shadow-none",
  "[:hover:not(:disabled),[data-pressed]]:bg-destructive/90",
];

const OUTLINE = [
  "[--control-icon-color:var(--contrast-muted-foreground)] border-input bg-popover",
  "not-dark:bg-clip-padding text-foreground shadow-xs/5",
  "not-disabled:not-active:not-data-pressed:before:shadow-[0_1px_--theme(--color-black/4%)]",
  "dark:bg-input/32 dark:not-disabled:before:shadow-[0_-1px_--theme(--color-white/2%)]",
  "dark:not-disabled:not-active:not-data-pressed:before:shadow-[0_-1px_--theme(--color-white/6%)]",
  "[:disabled,:active,[data-pressed]]:shadow-none",
  "[:hover:not(:disabled),[data-pressed]]:bg-accent/50",
  "dark:[:hover:not(:disabled),[data-pressed]]:bg-input/64",
];

const STOP = [
  "border-transparent bg-[var(--stop)] text-white",
  "[:hover:not(:disabled),[data-pressed]]:opacity-90",
];

const buttonVariants = cva(BASE, {
  defaultVariants: { size: "sm", variant: "outline" },
  variants: {
    size: {
      sm: "h-8 gap-1.5 px-[calc(--spacing(2.5)-1px)] sm:h-7",
      "icon-xs": "size-5 rounded-md before:rounded-[calc(var(--radius-md)-1px)]",
      "icon-sm": "size-8 sm:size-7",
      "icon-sm-pill": "size-8 rounded-full before:rounded-full sm:size-7",
    },
    variant: {
      default: DEFAULT,
      destructive: DESTRUCTIVE,
      ghost: GHOST,
      "ghost-muted": GHOST_MUTED,
      outline: OUTLINE,
      stop: STOP,
    },
  },
});

type ButtonProps = useRender.ComponentProps<"button"> & VariantProps<typeof buttonVariants>;

export function Button({ className, variant, size, render, ...props }: ButtonProps) {
  const own = {
    className: cn(buttonVariants({ size, variant }), className),
    "data-slot": "button",
    type: render ? undefined : ("button" as const),
  };

  return useRender({
    defaultTagName: "button",
    props: mergeProps<"button">(own, props),
    render,
  });
}
