import { Tooltip } from "@base-ui/react/tooltip";
import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import type { ComponentProps, ReactElement } from "react";

const REST_MS = 500;

const POPUP = [
  "readable relative flex max-w-72 whitespace-normal wrap-anywhere rounded-md border",
  "border-border bg-popover px-2 py-1 text-popover-foreground text-xs leading-snug shadow-md/5",
  "not-dark:bg-clip-padding",
].join(" ");

export type Why = string | null;

type ReasonProps = {
  about?: string | undefined;
  children: ReactElement;
  isQuiet?: boolean;
  side?: "top" | "bottom" | "left";
  why?: Why;
};

function letEscapeOn(_: boolean, change: Tooltip.Root.ChangeEventDetails): void {
  if (change.reason === "escape-key") {
    change.allowPropagation();
  }
}

export function Reason({ about, children, isQuiet, side = "top", why = null }: ReasonProps) {
  const text = why ?? about;

  return (
    <Tooltip.Root disabled={isQuiet || text === undefined} onOpenChange={letEscapeOn}>
      <Tooltip.Trigger closeOnClick={why === null} delay={REST_MS} render={children} />
      <Tooltip.Portal>
        <Tooltip.Positioner
          className="z-[140] max-w-(--available-width)"
          collisionPadding={8}
          side={side}
          sideOffset={4}
        >
          <Tooltip.Popup className={POPUP} data-slot="reason-popup">
            {text}
          </Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}

type PressProps = Omit<ComponentProps<typeof Button>, "onClick"> & {
  about?: string | undefined;
  onPress: () => void;
  why?: Why;
};

export const COMPACT = "h-7 text-sm [&_svg:not([class*='size-'])]:size-4";

export function Press({ about, className, onPress, why = null, ...rest }: PressProps) {
  return (
    <Reason about={about} why={why}>
      <Button
        aria-description={why ?? about}
        aria-disabled={why !== null}
        className={cn(COMPACT, className)}
        onClick={why === null ? onPress : undefined}
        {...rest}
      />
    </Reason>
  );
}
