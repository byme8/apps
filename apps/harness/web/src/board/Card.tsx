import { useDraggable } from "@dnd-kit/core";
import { cn } from "@nobs/ui-kit-web/cn";
import { memo, type ReactNode } from "react";

import type { BoardCard } from "../link/types";
import { openCard } from "./acts";
import { CardActs } from "./CardActs";
import { ForkedFrom } from "./card/Fork";
import { Meta } from "./card/Meta";
import { setCurrent } from "./current";
import { Label } from "./Label";
import { nameOfCard } from "./words";

const CARD = [
  "group/card relative scroll-mt-9 scroll-mb-2 overflow-hidden rounded-lg border border-border",
  "bg-card has-[[data-opens]:focus-visible]:outline-2",
  "has-[[data-opens]:focus-visible]:outline-ring",
  "has-[[data-opens]:focus-visible]:-outline-offset-2",
].join(" ");

const OPENS = [
  "flex w-full cursor-pointer select-none flex-col items-start gap-0.5 px-2 py-1.5 text-left",
  "outline-none hover:bg-accent",
].join(" ");

const SMALL = "text-muted-foreground text-small wrap-anywhere";

const BESIDE_ALL = "[&>:first-child]:pe-16";
const BESIDE_FORK = "[&>:first-child]:pe-6";

type CardProps = { card: BoardCard; isCurrent: boolean; isHome: boolean };
type FrameProps = { thread: number; children: ReactNode };

function Inside({ card, isCurrent, isHome }: CardProps) {
  const { thread, label, line, title, parent, risk, forkedFrom, canMove } = card;

  return (
    <>
      <button
        aria-label={nameOfCard(card)}
        className={cn(OPENS, label === null && (canMove ? BESIDE_ALL : BESIDE_FORK))}
        data-home={isHome ? "" : undefined}
        data-opens=""
        onClick={() => openCard(thread)}
        tabIndex={isCurrent ? 0 : -1}
        type="button"
      >
        {label && <Label label={label} />}
        {parent !== null && <span className={cn(SMALL, "line-clamp-1")}>↳ {parent}</span>}
        {forkedFrom !== null && <ForkedFrom title={forkedFrom} />}
        <span className="wrap-anywhere line-clamp-3 font-medium text-sm">{title}</span>
        {line !== "" && <span className={cn(SMALL, "line-clamp-8")}>{line}</span>}
        {risk !== null && <span className="text-[var(--warning)] text-small">{risk}</span>}
        <Meta card={card} />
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
  const { listeners, setNodeRef, isDragging } = useDraggable({
    id: thread,
    data: { kind: "card", thread },
  });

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

function textOf(value: BoardCard[keyof BoardCard]): unknown {
  return Array.isArray(value) ? JSON.stringify(value) : value;
}

function isSame(before: CardProps, now: CardProps): boolean {
  const names = Object.keys(now.card) as (keyof BoardCard)[];

  const isSameCard = names.every((name) => textOf(before.card[name]) === textOf(now.card[name]));

  const isSamePlace = before.isCurrent === now.isCurrent && before.isHome === now.isHome;

  return isSameCard && isSamePlace;
}

export const Card = memo(function Card({ card, isCurrent, isHome }: CardProps) {
  const Frame = card.canMove ? Movable : Still;

  return (
    <Frame thread={card.thread}>
      <Inside card={card} isCurrent={isCurrent} isHome={isHome} />
    </Frame>
  );
}, isSame);
