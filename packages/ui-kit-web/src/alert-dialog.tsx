import { AlertDialog as Base } from "@base-ui/react/alert-dialog";
import { type ComponentProps, type MouseEvent, useRef } from "react";

import { cn } from "./cn";
import { hasPopup } from "./place";

export const BACKDROP = [
  "fixed inset-0 z-50 bg-background/60 backdrop-blur-xs transition-opacity duration-200",
  "data-starting-style:opacity-0 dark:bg-background/64",
].join(" ");

export const POPUP = [
  "relative row-start-2 flex max-h-full min-h-0 w-full min-w-0 max-w-lg flex-col rounded-2xl",
  "border border-border bg-popover text-popover-foreground outline-none",
  "shadow-[0_24px_64px_-24px_rgb(0_0_0/65%)] transition-[scale,opacity] duration-200 ease-in-out",
  "data-starting-style:scale-98 data-starting-style:opacity-0",
  "motion-reduce:transition-none",
];

export const VIEWPORT = [
  "fixed inset-0 z-50 grid grid-rows-[1fr_auto_1fr] justify-items-center p-4",
].join(" ");

export const HEADER = "flex min-h-0 flex-col gap-2 overflow-y-auto p-6 text-left";
export const TITLE = "wrap-anywhere shrink-0 font-semibold text-xl leading-snug";

export const FOOTER = [
  "flex shrink-0 flex-row flex-wrap justify-end gap-2 rounded-b-[calc(var(--radius-2xl)-1px)]",
  "border-border border-t bg-muted/72 px-6 py-4",
].join(" ");

type AlertDialogProps = {
  className?: string;
  initialFocus: NonNullable<Base.Popup.Props["initialFocus"]>;
  onCancel: () => void;
  children: Base.Popup.Props["children"];
};

function usePressOutside(onPress: () => void) {
  const isFromHere = useRef(false);

  return {
    onPointerDown: ({ target, currentTarget }: MouseEvent) => {
      isFromHere.current = target === currentTarget;
    },
    onClick: ({ target, currentTarget }: MouseEvent) => {
      if (target === currentTarget && isFromHere.current) {
        onPress();
      }
    },
  };
}

export function AlertDialog({ className, initialFocus, onCancel, children }: AlertDialogProps) {
  const outside = usePressOutside(onCancel);

  return (
    <Base.Root
      onOpenChange={(_, { reason, cancel }) => {
        cancel();

        if (reason === "escape-key" && !hasPopup()) {
          onCancel();
        }
      }}
      open
    >
      <Base.Portal>
        <Base.Backdrop className={BACKDROP} data-slot="alert-dialog-backdrop" />
        <Base.Viewport className={VIEWPORT} data-slot="alert-dialog-viewport" {...outside}>
          <Base.Popup
            className={cn(POPUP, className)}
            data-slot="alert-dialog-popup"
            finalFocus={false}
            initialFocus={initialFocus}
          >
            {children}
          </Base.Popup>
        </Base.Viewport>
      </Base.Portal>
    </Base.Root>
  );
}

export function AlertDialogHeader({ className, ...props }: ComponentProps<"div">) {
  return <div className={cn(HEADER, className)} data-slot="alert-dialog-header" {...props} />;
}

export function AlertDialogFooter(props: ComponentProps<"div">) {
  return <div className={FOOTER} data-slot="alert-dialog-footer" {...props} />;
}

export function AlertDialogTitle(props: Base.Title.Props) {
  return <Base.Title className={TITLE} data-slot="alert-dialog-title" {...props} />;
}

export function AlertDialogDescription({ className, ...props }: ComponentProps<"div">) {
  return (
    <Base.Description
      className={cn("wrap-anywhere shrink-0 text-muted-foreground text-sm", className)}
      data-slot="alert-dialog-description"
      render={<div />}
      {...props}
    />
  );
}
