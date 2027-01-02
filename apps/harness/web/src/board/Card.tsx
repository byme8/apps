import { useDraggable } from "@dnd-kit/core";
import { cn } from "@nobs/ui-kit-web/cn";
import { memo, type ReactNode } from "react";

import type { BoardCard } from "../link/types";
import { openCard } from "./acts";
import { CardActs } from "./CardActs";
import { setCurrent } from "./current";
import { Label } from "./Label";
import { nameOfCard } from "./words";

const CARD = [
  "group/card relative scroll-mt-9 scroll-mb-2 overflow-hidden rounded-lg border border-border",
  "bg-card",
].join(" ");

const OPENS = [
  "flex w-full cursor-pointer select-none flex-col items-start gap-0.5 px-2 py-1.5 text-left",
  "outline-none hover:bg-accent focus-visible:ring-2 focus-visible:ring-inset",
  "focus-visible:ring-ring",
].join(" ");

const SMALL = "text-muted-foreground text-small wrap-anywhere";

type CardProps = { card: BoardCard; isCurrent: boolean };
type FrameProps = { thread: number; children: ReactNode };

function Inside({ card, isCurrent }: CardProps) {
  const { thread, column, label, line, title, folder, parent } = card;

  return (
    <>
      <button
        aria-label={nameOfCard(card)}
        className={OPENS}
        data-home={isCurrent ? "" : undefined}
        data-opens=""
        onClick={() => openCard(thread)}
        tabIndex={isCurrent ? 0 : -1}
        type="button"
      >
        {column === "needsYou" && label && <Label label={label} />}
        {parent !== null && <span className={cn(SMALL, "line-clamp-1")}>↳ {parent}</span>}
        <span className="wrap-anywhere line-clamp-3 font-medium text-sm">{title}</span>
        {line !== "" && <span className={cn(SMALL, "line-clamp-4")}>{line}</span>}
        <span className={cn(SMALL, "line-clamp-1")}>{folder}</span>
      </button>
      <CardActs card={card} isCurrent={isCurrent} />
    </>
  );
}

function Still({ thread, children }: FrameProps) {
  return (
    <li className={CARD} data-card={thread} onFocus={() => setCurrent(thread)}>
      {children}
    </li>
  );
}

function Movable({ thread, children }: FrameProps) {
  const { listeners, setNodeRef, isDragging } = useDraggable({ id: thread });

  return (
    <li
      className={cn(CARD, isDragging && "opacity-40")}
      data-card={thread}
      onFocus={() => setCurrent(thread)}
      ref={setNodeRef}
      {...listeners}
    >
      {children}
    </li>
  );
}

function isSame(before: CardProps, now: CardProps): boolean {
  const names = Object.keys(now.card) as (keyof BoardCard)[];

  const isSameCard = names.every((name) => before.card[name] === now.card[name]);

  return isSameCard && before.isCurrent === now.isCurrent;
}

export const Card = memo(function Card({ card, isCurrent }: CardProps) {
  const Frame = card.canDrop ? Movable : Still;

  return (
    <Frame thread={card.thread}>
      <Inside card={card} isCurrent={isCurrent} />
    </Frame>
  );
}, isSame);
