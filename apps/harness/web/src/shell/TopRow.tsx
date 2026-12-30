import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { MenuIcon } from "lucide-react";

import { DetailsButton } from "../details/DetailsButton";
import { UsageButton } from "../limits/UsageButton";
import type { Head } from "../link/types";
import { Gear } from "../settings/Gear";
import { TerminalButton } from "../terminal/TerminalButton";
import { TITLE_BAR } from "./drag";
import { openOver, useNarrow } from "./over";
import { Title } from "./Title";
import { THREADS_TIP } from "./words";

const SHORT_NAME = 6;
const ROW = "flex h-13 w-full shrink-0 items-center overflow-hidden pr-3";

function FolderName({ name }: { name: string }) {
  const gives = [...name].length > SHORT_NAME ? "min-w-12 shrink-[1000]" : "shrink-0";

  return (
    <span
      aria-label={`Folder: ${name}`}
      className={cn("truncate text-muted-foreground text-sm", gives)}
      role="img"
    >
      {name}
    </span>
  );
}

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
  const isAlone = useNarrow();

  return (
    <header className={cn(ROW, isAlone ? "gap-2 pl-21.5" : "pl-5")} {...TITLE_BAR}>
      {isAlone && <ThreadsButton />}
      {head && (
        <div className="flex min-w-0 flex-1 items-center">
          <FolderName name={head.folder} />
          <span aria-hidden className="mr-0.5 ml-2 shrink-0 text-muted-foreground/60 text-sm">
            /
          </span>
          <Title head={head} key={head.thread} />
        </div>
      )}
      {head && <TerminalButton />}
      {head && <DetailsButton />}
      {isAlone && <UsageButton />}
      {isAlone && <Gear />}
    </header>
  );
}
