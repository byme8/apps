import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { ArchiveIcon } from "lucide-react";
import type { MouseEvent } from "react";

import type { BoardCard } from "../link/types";
import { STILL_ACTIVE } from "../sidebar/StateSlot";
import { finish, settle } from "./acts";

const FOOT = [
  "flex h-7 w-full cursor-pointer items-center justify-center border-border border-t font-medium",
  "text-small outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring",
  "focus-visible:ring-inset aria-disabled:cursor-not-allowed aria-disabled:opacity-64",
].join(" ");

const CORNER = [
  "absolute end-1 top-1 bg-card opacity-0 group-hover/card:opacity-100",
  "group-has-[:focus-visible]/card:opacity-100 aria-disabled:opacity-0",
  "group-hover/card:aria-disabled:opacity-64",
  "group-has-[:focus-visible]/card:aria-disabled:opacity-64",
  "pointer-coarse:opacity-100",
].join(" ");

type ActsProps = { card: BoardCard; isCurrent: boolean };

function once(run: () => void): (event: MouseEvent) => void {
  return ({ detail }) => {
    if (detail < 2) {
      run();
    }
  };
}

function Settle({ card, isCurrent }: ActsProps) {
  const { title, canSettle, asksToSettle, column } = card;
  const word = asksToSettle ? "Settle…" : "Settle";

  const shared = {
    "aria-description": canSettle ? undefined : STILL_ACTIVE,
    "aria-disabled": canSettle ? undefined : true,
    "aria-label": `${word} ${title}`,
    onClick: once(() => settle(card)),
    tabIndex: isCurrent ? 0 : -1,
  };

  if (column === "done") {
    return (
      <button
        {...shared}
        className={cn(FOOT, "text-muted-foreground")}
        data-tip={canSettle ? undefined : STILL_ACTIVE}
        type="button"
      >
        {word}
      </button>
    );
  }

  return (
    <Button
      {...shared}
      className={CORNER}
      data-tip={canSettle ? word : STILL_ACTIVE}
      size="icon-xs"
      variant="ghost-muted"
    >
      <ArchiveIcon className="size-3.5" />
    </Button>
  );
}

export function CardActs({ card, isCurrent }: ActsProps) {
  const { thread, title, hasDone, column } = card;

  return (
    <>
      {column !== "working" && <Settle card={card} isCurrent={isCurrent} />}
      {hasDone && column !== "done" && (
        <button
          aria-label={`Done: ${title}`}
          className={FOOT}
          onClick={once(() => finish(thread))}
          tabIndex={isCurrent ? 0 : -1}
          type="button"
        >
          Done
        </button>
      )}
    </>
  );
}
