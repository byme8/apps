import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { MenuIcon } from "lucide-react";

import { ApparatusButton } from "../board/ApparatusButton";
import { NewTaskButton } from "../board/newTask/NewTaskButton";
import { ViewSwitch } from "../board/ViewSwitch";
import { DetailsButton } from "../details/DetailsButton";
import { UsageButton } from "../limits/UsageButton";
import type { Head } from "../link/types";
import { useSeen } from "../link/store";
import { Gear } from "../settings/Gear";
import { TerminalButton } from "../terminal/TerminalButton";
import { TITLE_BAR } from "./drag";
import { openOver, useNarrow, useSidebarHidden } from "./over";
import { Place } from "./Place";
import { THREADS_TIP } from "./words";

const ROW = "flex h-13 w-full shrink-0 items-center overflow-hidden pr-3";

function ThreadsButton() {
  return (
    <Button
      aria-label="Threads"
      data-tip={THREADS_TIP}
      onClick={openOver}
      size="icon-sm"
      variant="ghost-muted"
    >
      <MenuIcon />
    </Button>
  );
}

export function TopRow({ head }: { head: Head | null }) {
  const isAlone = useSidebarHidden();
  const isNarrow = useNarrow();
  const isOn = useSeen(({ apparatus }) => apparatus.isOn);
  const hasTools = isAlone && !(isNarrow && isOn);

  return (
    <header className={cn(ROW, isAlone ? "gap-2 pl-21.5" : "pl-5")} {...TITLE_BAR}>
      {isAlone && <ThreadsButton />}
      <Place head={head} />
      {head && <TerminalButton />}
      {head && <DetailsButton />}
      <NewTaskButton />
      <ApparatusButton />
      {hasTools && <UsageButton />}
      {hasTools && <Gear />}
      <ViewSwitch />
    </header>
  );
}
