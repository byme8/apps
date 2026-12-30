import { Tooltip } from "@base-ui/react/tooltip";
import { MenuItem } from "@nobs/ui-kit-web/menu";
import type { ReactNode } from "react";

const POPUP = [
  "max-w-80 rounded-md border border-border bg-popover px-2 py-1 text-popover-foreground",
  "text-xs leading-snug shadow-md/5",
].join(" ");

export function RefusedItem({ why, children }: { why: string; children: ReactNode }) {
  return (
    <Tooltip.Root>
      <Tooltip.Trigger
        delay={500}
        render={
          <MenuItem
            aria-description={why}
            className="cursor-default data-disabled:pointer-events-auto"
            disabled
          />
        }
      >
        {children}
      </Tooltip.Trigger>
      <Tooltip.Portal aria-hidden="true">
        <Tooltip.Positioner className="pointer-events-none z-[140]" sideOffset={4}>
          <Tooltip.Popup className={POPUP} data-slot="tooltip-popup">
            {why}
          </Tooltip.Popup>
        </Tooltip.Positioner>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}
