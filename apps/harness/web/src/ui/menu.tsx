import { ContextMenu } from "@base-ui/react/context-menu";
import { Menu } from "@base-ui/react/menu";
import { type ReactElement, type ReactNode, useEffect } from "react";

import { cn } from "./cn";

export const POPUP = [
  "relative flex min-w-[min(10rem,calc(100vw-2rem))] max-w-[calc(100vw-2rem)]",
  "origin-(--transform-origin) rounded-lg border border-border bg-popover",
  "shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] outline-none",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

export const ITEM = [
  "flex min-h-7 cursor-pointer select-none items-center gap-2 rounded-sm px-2 py-1 text-sm",
  "text-foreground outline-none data-disabled:pointer-events-none data-disabled:opacity-64",
  "data-highlighted:bg-accent data-highlighted:text-accent-foreground [&>svg]:size-4",
  "[&>svg]:shrink-0 [&>svg]:opacity-80",
].join(" ");

const DESTRUCTIVE = [
  "text-destructive-foreground data-highlighted:bg-destructive/10",
  "data-highlighted:text-destructive-foreground",
].join(" ");

export const LIST = "max-h-(--available-height) w-full overflow-y-auto p-1";

type MenuProps = {
  children: ReactElement;
  items: ReactNode;
  onOpenChange?: (isOpen: boolean) => void;
};

export function AroundMenu({ children, items, onOpenChange }: MenuProps) {
  return (
    <ContextMenu.Root {...(onOpenChange ? { onOpenChange } : {})}>
      <ContextMenu.Trigger render={children} />
      <ContextMenu.Portal>
        <ContextMenu.Positioner className="z-[130]">
          <ContextMenu.Popup className={POPUP} data-slot="menu-popup">
            <div className={LIST}>{items}</div>
          </ContextMenu.Popup>
        </ContextMenu.Positioner>
      </ContextMenu.Portal>
    </ContextMenu.Root>
  );
}

export type Point = { x: number; y: number };

type MenuAtProps = {
  at: Point;
  children: ReactNode;
  isModal?: boolean;
  label: string;
  onClose: () => void;
  onGone: () => void;
};

export function MenuAt({ at, children, isModal = true, label, onClose, onGone }: MenuAtProps) {
  useEffect(() => onGone, [onGone]);

  return (
    <Menu.Root modal={isModal} onOpenChange={(isOpen) => !isOpen && onClose()} open>
      <Menu.Portal>
        <Menu.Positioner
          align="start"
          anchor={{ getBoundingClientRect: () => new DOMRect(at.x, at.y, 0, 0) }}
          className="z-[130]"
          side="bottom"
        >
          <Menu.Popup
            aria-label={label}
            className={POPUP}
            data-slot="menu-popup"
            finalFocus={false}
          >
            <div className={LIST}>{children}</div>
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}

type MenuItemProps = ContextMenu.Item.Props & { isDestructive?: boolean; keys?: string };

export function MenuItem({ className, isDestructive, keys, children, ...rest }: MenuItemProps) {
  return (
    <ContextMenu.Item
      className={cn(ITEM, isDestructive && DESTRUCTIVE, className)}
      data-slot="menu-item"
      {...rest}
    >
      {children}
      {keys && (
        <span aria-hidden className="ml-auto pl-6 text-muted-foreground text-xs">
          {keys}
        </span>
      )}
    </ContextMenu.Item>
  );
}

export function MenuSeparator() {
  return <ContextMenu.Separator className="mx-2 my-1 h-px bg-border" data-slot="menu-separator" />;
}
