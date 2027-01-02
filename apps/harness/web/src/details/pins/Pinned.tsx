import { cn } from "@nobs/ui-kit-web/cn";

import type { PinnedItem } from "../../link/types";
import { LINE, SECTION } from "../rows";
import { PinRow } from "./PinRow";

const MOST_ROWS = 6;

export function Pinned({ pins }: { pins: PinnedItem[] }) {
  const scrolls = pins.length > MOST_ROWS;

  return (
    <div className={SECTION}>
      <div className={cn(LINE, "text-muted-foreground")}>Pinned</div>
      <ul aria-label="Pinned" className={cn(scrolls && "h-52 overflow-y-auto overscroll-contain")}>
        {pins.map((pin) => (
          <PinRow key={pin.name.toLowerCase()} pin={pin} />
        ))}
      </ul>
    </div>
  );
}
