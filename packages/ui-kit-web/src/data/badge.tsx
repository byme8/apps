import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";

import { cn } from "../cn";

const BASE = [
  "inline-flex h-5 shrink-0 items-center gap-1 whitespace-nowrap rounded-md border px-1.5",
  "align-middle font-medium text-xs [&>svg]:size-3 [&>svg]:shrink-0",
];

const badgeVariants = cva(BASE, {
  defaultVariants: { variant: "neutral" },
  variants: {
    variant: {
      neutral: "border-border bg-muted/60 text-muted-foreground",
      brand: "border-accent-brand/32 bg-accent-brand/8 text-accent-brand",
      success: "border-success/32 bg-success/8 text-success",
      warning: "border-warning/32 bg-warning/8 text-warning",
      error: "border-destructive/32 bg-destructive/8 text-destructive-foreground",
    },
  },
});

type BadgeProps = ComponentProps<"span"> & VariantProps<typeof badgeVariants>;

export function Badge({ className, variant, ...props }: BadgeProps) {
  return (
    <span className={cn(badgeVariants({ variant }), className)} data-slot="badge" {...props} />
  );
}
