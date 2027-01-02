import { useDndContext, useDraggable, useDroppable } from "@dnd-kit/core";
import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronDownIcon } from "lucide-react";
import type { KeyboardEvent, ReactNode } from "react";

import { useSeen } from "../../link/store";
import type { BoardLane } from "../../link/types";
import { lookOfLanding } from "../../sidebar/drag/landing";
import { fold, moveBoard } from "../acts";
import { setRow } from "../current";
import { heldOf } from "./held";
import { keyOfRow, type Part, stepOf } from "./rows";

const ROW = [
  "flex w-full cursor-pointer select-none scroll-mt-9 items-center gap-2 rounded-md px-2 py-1.5",
  "text-left text-small outline-none hover:bg-accent",
  "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

type RowProps = {
  lane: BoardLane;
  part: Part;
  counts: string;
  home: string | null;
  shown?: string[];
};

function useLanding(board: string): string {
  const { active, over } = useDndContext();
  const held = heldOf(active);
  const target = heldOf(over);

  return useSeen(({ boardLanes: { lanes } }) => {
    if (held?.kind !== "lane" || held.board === board) {
      return "";
    }

    const placeOf = (wanted: string) => lanes.findIndex((lane) => lane.board === wanted);
    const isAbove = placeOf(board) < placeOf(held.board);
    const isOver = target?.kind === "lane" && target.board === board;

    return lookOfLanding({ kind: "reorders", isAbove }, isOver);
  });
}

function press(event: KeyboardEvent, { board, isFolded }: BoardLane, shown?: string[]): void {
  const { key, altKey, ctrlKey, metaKey, shiftKey } = event;
  const isMove = altKey && (key === "ArrowUp" || key === "ArrowDown");
  const isFold = !altKey && (key === "ArrowLeft" || key === "ArrowRight");

  if (ctrlKey || metaKey || shiftKey || !(isMove || isFold)) {
    return;
  }

  event.preventDefault();

  if (isMove) {
    const step = stepOf(board, key === "ArrowUp", shown);

    if (step) {
      moveBoard(board, step);
    }
  } else if (isFolded === (key === "ArrowRight")) {
    fold(board, !isFolded);
  }
}

function dataOf({ board, name }: BoardLane) {
  return { kind: "lane", board, name };
}

function LaneRow({ lane, part, counts, home, shown }: RowProps) {
  const { board, name, isFolded } = lane;
  const row = { board, part };
  const key = keyOfRow(row);
  const { listeners, setNodeRef } = useDraggable({ id: key, data: dataOf(lane) });

  return (
    <button
      aria-expanded={!isFolded}
      aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
      aria-label={`${name}, ${counts}`}
      className={ROW}
      data-home={key === home ? "" : undefined}
      data-lane-row={key}
      data-tip="Click to fold. Drag, or Alt with an arrow key, to move."
      onClick={() => {
        setRow(row);
        fold(board, !isFolded);
      }}
      onFocus={() => setRow(row)}
      onKeyDown={(event) => press(event, lane, shown)}
      ref={setNodeRef}
      type="button"
      {...listeners}
    >
      <ChevronDownIcon
        aria-hidden
        className={cn(
          "size-3 shrink-0 text-muted-foreground transition-transform",
          isFolded && "-rotate-90",
        )}
      />
      <span className="min-w-0 truncate font-medium">{name}</span>
      <span className="shrink-0 text-muted-foreground tabular-nums">{counts}</span>
    </button>
  );
}

export function Lane({ children, ...props }: RowProps & { children: ReactNode }) {
  const { lane, part } = props;
  const { board, name, isFolded } = lane;
  const isHeld = heldOf(useDndContext().active)?.kind === "lane";
  const landing = useLanding(board);

  const { setNodeRef } = useDroppable({
    id: keyOfRow({ board, part }),
    data: dataOf(lane),
    disabled: !isHeld,
  });

  return (
    <section
      aria-label={name}
      className={cn("relative flex flex-col", landing, landing && "after:z-20")}
      data-lane={board}
      ref={setNodeRef}
    >
      <h3 className="font-normal">
        <LaneRow {...props} />
      </h3>
      {!isFolded && children}
    </section>
  );
}
