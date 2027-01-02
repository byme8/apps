import { Button } from "@nobs/ui-kit-web/button";
import { ArchiveIcon, ArrowRightIcon } from "lucide-react";

import type { BoardCard } from "../link/types";
import { STILL_ACTIVE } from "../sidebar/StateSlot";
import { moveTo, settle } from "./acts";
import { Ask } from "./card/Ask";
import { useBelow } from "./card/Below";
import { Fork } from "./card/Fork";
import { Go } from "./card/Go";
import { SMALL_BUTTON } from "./card/looks";
import { MoveTo } from "./card/MoveTo";
import { once } from "./card/once";
import { StartNow } from "./card/StartNow";

const CORNER = [
  "absolute end-1 top-1 flex gap-0.5 rounded-md bg-card opacity-0 group-hover/card:opacity-100",
  "group-has-[:focus-visible]/card:opacity-100 has-[[data-popup-open]]:opacity-100",
  "pointer-coarse:opacity-100",
].join(" ");

type ActsProps = { card: BoardCard; tabIndex: number };

export function Settle({ card, tabIndex }: ActsProps) {
  const { title, canSettle, asksToSettle, column } = card;
  const word = asksToSettle ? "Settle…" : "Settle";
  const isShort = column !== "done";
  const tip = isShort ? word : undefined;

  return (
    <Button
      aria-description={canSettle ? undefined : STILL_ACTIVE}
      aria-disabled={canSettle ? undefined : true}
      aria-label={`${word} ${title}`}
      className={isShort ? undefined : SMALL_BUTTON}
      data-tip={canSettle ? tip : STILL_ACTIVE}
      onClick={once(() => settle(card))}
      size={isShort ? "icon-xs" : "sm"}
      tabIndex={tabIndex}
      variant={isShort ? "ghost-muted" : "outline"}
    >
      {isShort ? <ArchiveIcon className="size-3.5" /> : word}
    </Button>
  );
}

export function Done({ card: { thread, title }, tabIndex }: ActsProps) {
  return (
    <Button
      aria-label={`Done: ${title}`}
      className={SMALL_BUTTON}
      onClick={once(() => moveTo(thread, "done"))}
      tabIndex={tabIndex}
    >
      Done
    </Button>
  );
}

export function CardActs({ card, isCurrent }: { card: BoardCard; isCurrent: boolean }) {
  const { thread, title, column, label, canMove, canStart, go } = card;
  const tabIndex = isCurrent ? 0 : -1;
  const { count, list } = useBelow(card, tabIndex);
  const isDone = column === "done";
  const hasDone = label === "check" && canMove;
  const canFork = label !== "waiting";
  const canLeave = canMove || (column !== "working" && !isDone);

  return (
    <>
      {(go !== null || canStart || hasDone || count || isDone) && (
        <div className="flex flex-wrap gap-1.5 px-2 pb-2">
          {go !== null && <Go tabIndex={tabIndex} thread={thread} title={title} />}
          {canStart && <StartNow tabIndex={tabIndex} thread={thread} title={title} />}
          {hasDone && <Done card={card} tabIndex={tabIndex} />}
          {isDone && <Settle card={card} tabIndex={tabIndex} />}
          {count}
        </div>
      )}
      <Ask card={card} className="mx-2 mb-2" />
      {list}
      {(canFork || canLeave) && (
        <div className={CORNER}>
          {canFork && <Fork card={card} tabIndex={tabIndex} />}
          {canMove && (
            <MoveTo card={card} className="" size="icon-xs" tabIndex={tabIndex} tip="Move to">
              <ArrowRightIcon className="size-3.5" />
            </MoveTo>
          )}
          {canLeave && !isDone && <Settle card={card} tabIndex={tabIndex} />}
        </div>
      )}
    </>
  );
}
