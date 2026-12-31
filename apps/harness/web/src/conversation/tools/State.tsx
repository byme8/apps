import { cn } from "@nobs/ui-kit-web/cn";
import { CircleQuestionMarkIcon, LoaderIcon, ShieldIcon } from "lucide-react";

import type { Asks } from "../../link/types";

const STATE = "flex shrink-0 items-center gap-1.5 text-small text-muted-foreground";

type StateProps = {
  asks: Asks | null;
  word: string | undefined;
  isBad: boolean;
  isBusy: boolean;
};

function colorOf(asks: Asks | null, isBad: boolean): string {
  if (asks) {
    return asks === "permission" ? "text-warning" : "text-asking";
  }

  return isBad ? "text-destructive-foreground" : "";
}

export function State({ asks, word, isBad, isBusy }: StateProps) {
  const Mark = asks === "permission" ? ShieldIcon : CircleQuestionMarkIcon;

  if (word === undefined) {
    return isBusy ? (
      <LoaderIcon aria-hidden className="size-3.5 shrink-0 animate-spin text-muted-foreground" />
    ) : null;
  }

  return (
    <span className={cn(STATE, colorOf(asks, isBad))}>
      {asks && <Mark aria-hidden className="size-3.5" />}
      {word}
    </span>
  );
}
