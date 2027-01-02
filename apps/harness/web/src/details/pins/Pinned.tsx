import { cn } from "@nobs/ui-kit-web/cn";

import type { PinnedPage } from "../../link/types";
import { LINE, SECTION } from "../rows";
import { PinRow } from "./PinRow";

const MOST_ROWS = 6;

export function Pinned({ pages }: { pages: PinnedPage[] }) {
  const scrolls = pages.length > MOST_ROWS;

  return (
    <div className={SECTION}>
      <div className={cn(LINE, "text-muted-foreground")}>Pinned</div>
      <ul aria-label="Pinned" className={cn(scrolls && "h-52 overflow-y-auto overscroll-contain")}>
        {pages.map((page) => (
          <PinRow key={page.name.toLowerCase()} page={page} />
        ))}
      </ul>
    </div>
  );
}
