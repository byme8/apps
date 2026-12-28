import { Menu } from "@base-ui/react/menu";
import { ChevronRightIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "./cn";
import { ITEM, LIST, POPUP } from "./menu";

type SubmenuProps = { label: string; children: ReactNode };

export function Submenu({ label, children }: SubmenuProps) {
  return (
    <Menu.SubmenuRoot>
      <Menu.SubmenuTrigger
        className={cn(ITEM, "data-popup-open:bg-accent")}
        data-slot="menu-submenu-trigger"
      >
        {label}
        <ChevronRightIcon aria-hidden className="-me-0.5 ms-auto" />
      </Menu.SubmenuTrigger>
      <Menu.Portal>
        <Menu.Positioner className="z-[130]">
          <Menu.Popup aria-label={label} className={POPUP} data-slot="menu-popup">
            <div className={LIST}>{children}</div>
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.SubmenuRoot>
  );
}
