import { Popover } from "@base-ui/react/popover";
import { type ReactElement, type ReactNode, useRef } from "react";

import { cn } from "../cn";

const POPUP = [
  "flex origin-(--transform-origin) flex-col overflow-hidden rounded-lg border border-border",
  "bg-popover text-popover-foreground outline-none transition-[scale,opacity] duration-100",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
  "data-ending-style:scale-98 data-starting-style:scale-98",
  "data-ending-style:opacity-0 data-starting-style:opacity-0",
  "motion-reduce:transition-none",
].join(" ");

const ALWAYS_IN_VIEW = { side: "shift", align: "shift" } as const;

type PickingPopoverProps = {
  align?: "start" | "center" | "end";
  children: ReactNode;
  className?: string;
  firstFocus?: string;
  isOpen: boolean;
  label: string;
  onGone: () => void;
  onOpen: (isOpen: boolean) => void;
  side?: "top" | "bottom";
  trigger: ReactElement;
};

function leaving(onGone: () => void): () => boolean {
  return () => {
    onGone();

    return false;
  };
}

function startingAt(id: string | undefined): () => HTMLElement | true {
  return () => (id ? document.getElementById(id) : null) ?? true;
}

function CloseByName() {
  return (
    <Popover.Close className="sr-only" tabIndex={-1}>
      Close
    </Popover.Close>
  );
}

export function PickingPopover(props: PickingPopoverProps) {
  const { align = "end", children, className, firstFocus, isOpen, label } = props;
  const { onGone, onOpen } = props;
  const control = useRef<HTMLButtonElement>(null);

  const settle = (isOpenNow: boolean): void => {
    if (!isOpenNow && document.activeElement === control.current) {
      onGone();
    }
  };

  return (
    <Popover.Root modal onOpenChange={onOpen} onOpenChangeComplete={settle} open={isOpen}>
      <Popover.Trigger ref={control} render={props.trigger} />
      <Popover.Portal>
        <Popover.Positioner
          align={align}
          className="z-[130]"
          collisionAvoidance={ALWAYS_IN_VIEW}
          collisionPadding={8}
          side={props.side ?? "top"}
          sideOffset={4}
        >
          <Popover.Popup
            aria-label={label}
            className={cn(POPUP, className)}
            data-slot="popover-popup"
            finalFocus={leaving(onGone)}
            initialFocus={startingAt(firstFocus)}
          >
            {children}
            <CloseByName />
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}
