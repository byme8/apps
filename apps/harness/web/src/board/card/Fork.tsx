import { Button } from "@nobs/ui-kit-web/button";
import { GitForkIcon } from "lucide-react";

import type { BoardCard } from "../../link/types";
import { openFork } from "../newTask/opening";
import { once } from "./once";

type ForkProps = { card: BoardCard; tabIndex: number };

export function Fork({ card: { thread, title, noFork }, tabIndex }: ForkProps) {
  return (
    <Button
      aria-description={noFork ?? undefined}
      aria-disabled={noFork === null ? undefined : true}
      aria-label={`Fork ${title}`}
      data-tip={noFork ?? "Fork"}
      onClick={once(() => openFork(thread))}
      size="icon-xs"
      tabIndex={tabIndex}
      variant="ghost-muted"
    >
      <GitForkIcon className="size-3.5" />
    </Button>
  );
}

export function ForkedFrom({ title }: { title: string }) {
  return (
    <span className="flex max-w-full items-start gap-1 text-muted-foreground text-small">
      <GitForkIcon aria-hidden className="mt-0.5 size-3 shrink-0" />
      <span className="wrap-anywhere line-clamp-1">{title}</span>
    </span>
  );
}
