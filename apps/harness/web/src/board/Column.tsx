import { useDndContext, useDroppable } from "@dnd-kit/core";
import { cn } from "@nobs/ui-kit-web/cn";
import { type ReactNode, useId } from "react";

import { useSeen } from "../link/store";
import type { BoardCard, BoardColumn } from "../link/types";
import { Card } from "./Card";
import { heldOf } from "./lanes/held";
import { canGoTo } from "./words";

const GROUND = "bg-[color-mix(in_srgb,var(--muted)_55%,var(--background))]";

export const CELL = cn("flex min-w-0 flex-col rounded-lg px-1 pb-1", GROUND);

const HEAD = cn(
  "sticky top-0 z-10 flex items-baseline -mx-1 justify-between gap-2 rounded-t-lg px-2.5 py-1.5",
  "font-medium text-small",
  GROUND,
);

export type Standing = { cards: BoardCard[]; current: number | null; home: string | null };

export function CardList({ cards, current, home }: Standing) {
  return (
    <ul className="flex flex-col gap-1.5">
      {cards.map((card) => (
        <Card
          card={card}
          isCurrent={card.thread === current}
          isHome={card.thread === current && home === null}
          key={card.thread}
        />
      ))}
    </ul>
  );
}

type ColumnProps = { column: BoardColumn; name: string; count: number; children: ReactNode };

export function Column({ column, name, count, children }: ColumnProps) {
  const heading = useId();

  return (
    <section aria-labelledby={heading} className={CELL} data-column={column}>
      <h2 className={HEAD} id={heading}>
        <span className="truncate">{name}</span>{" "}
        <span className="text-muted-foreground tabular-nums">{count}</span>
      </h2>
      {children}
    </section>
  );
}

type TakesProps = { column: BoardColumn; board: string | null; children: ReactNode };

export function TakesCards({ column, board, children }: TakesProps) {
  const held = heldOf(useDndContext().active);

  const isTaking = useSeen((seen) => {
    const card = seen.board.find(({ thread }) => held?.kind === "card" && thread === held.thread);

    return card !== undefined && canGoTo(card, column) && (board === null || card.board === board);
  });

  const { isOver, setNodeRef } = useDroppable({
    id: `${column}|${board ?? ""}`,
    data: { place: column },
    disabled: !isTaking,
  });

  return (
    <div
      className={cn(
        "grid min-w-0 rounded-lg",
        isOver && "relative after:pointer-events-none after:absolute after:inset-0 after:z-20",
        isOver && "after:rounded-lg after:ring-2 after:ring-primary after:ring-inset",
      )}
      ref={setNodeRef}
    >
      {children}
    </div>
  );
}
