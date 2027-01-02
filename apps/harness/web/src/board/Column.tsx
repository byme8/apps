import { useDndContext, useDroppable } from "@dnd-kit/core";
import { cn } from "@nobs/ui-kit-web/cn";
import { type ReactNode, useId } from "react";

import { useSeen } from "../link/store";
import type { BoardCard, BoardColumn, BoardPlace } from "../link/types";
import { Card } from "./Card";
import { canGoTo } from "./words";

const GROUND = "bg-[color-mix(in_srgb,var(--muted)_55%,var(--background))]";
const COLUMN = cn("flex min-w-0 flex-col rounded-lg px-1 pb-1", GROUND);

const HEAD = cn(
  "sticky top-0 z-10 flex items-baseline -mx-1 justify-between gap-2 rounded-t-lg px-2.5 py-1.5",
  "font-medium text-small",
  GROUND,
);

type ColumnProps = {
  column: BoardColumn;
  name: string;
  cards: BoardCard[];
  current: number | null;
};

export function Column({ column, name, cards, current }: ColumnProps) {
  const heading = useId();

  return (
    <section aria-labelledby={heading} className={COLUMN} data-column={column}>
      <h2 className={HEAD} id={heading}>
        <span className="truncate">{name}</span>{" "}
        <span className="text-muted-foreground tabular-nums">{cards.length}</span>
      </h2>
      <ul className="flex flex-col gap-1.5">
        {cards.map((card) => (
          <Card card={card} isCurrent={card.thread === current} key={card.thread} />
        ))}
      </ul>
    </section>
  );
}

export function TakesCards({ column, children }: { column: BoardPlace; children: ReactNode }) {
  const dragged = useDndContext().active?.id;

  const isTaking = useSeen(({ board }) => {
    return board.some((card) => card.thread === dragged && canGoTo(card, column));
  });

  const { isOver, setNodeRef } = useDroppable({ id: column, disabled: !isTaking });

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
