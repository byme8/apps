import {
  type Announcements,
  DndContext,
  type DragEndEvent,
  pointerWithin,
  useDndContext,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import { type ReactNode, useEffect, useState } from "react";

import { useSeen } from "../link/store";
import { useNarrow } from "../shell/over";
import { Chip, Floating } from "../sidebar/drag/Floating";
import { PressSensor } from "../sidebar/drag/PressSensor";
import { moveBoard, moveTo } from "./acts";
import { type Held, heldOf } from "./lanes/held";

const CANCELLED = "Moving was cancelled";
const EDGE = 0.12;

type Ends = Pick<DragEndEvent, "active" | "over">;

function takerOf({ active, over }: Ends): Held | null {
  const held = heldOf(active);
  const target = heldOf(over);

  if (held?.kind === "lane") {
    return target?.kind === "lane" && target.board !== held.board ? target : null;
  }

  return held?.kind === "card" && target?.kind === "place" ? target : null;
}

const SPOKEN: Announcements = {
  onDragStart: () => undefined,
  onDragOver: (ends) => {
    const taker = takerOf(ends);

    return taker ? `${heldOf(ends.active)?.name ?? ""} is over ${taker.name}` : undefined;
  },
  onDragEnd: (ends) => {
    const name = heldOf(ends.active)?.name ?? "";
    const taker = takerOf(ends);

    if (!taker) {
      return CANCELLED;
    }

    return taker.kind === "place" ? `${name} was moved to ${taker.name}` : `${name} was moved`;
  },
  onDragCancel: () => CANCELLED,
};

const LOOKS = {
  accessibility: { announcements: SPOKEN, screenReaderInstructions: { draggable: "" } },
  collisionDetection: pointerWithin,
};

const SCROLLS = {
  canScroll: (place: Element) => place.matches("[data-board]"),
  threshold: { x: 0, y: EDGE },
};

function drop(ends: Ends): void {
  const held = heldOf(ends.active);
  const taker = takerOf(ends);

  if (held?.kind === "lane" && taker?.kind === "lane") {
    moveBoard(held.board, { kind: "at", board: taker.board });
  } else if (held?.kind === "card" && taker?.kind === "place") {
    moveTo(held.thread, taker.place);
  }
}

function FollowsCards() {
  const cards = useSeen((seen) => seen.board);
  const lanes = useSeen((seen) => seen.boardLanes);
  const { active, droppableContainers, measureDroppableContainers } = useDndContext();
  const isDragging = active !== null;

  useEffect(() => {
    if (isDragging) {
      measureDroppableContainers(droppableContainers.getEnabled().map(({ id }) => id));
    }
  }, [cards, lanes, isDragging, droppableContainers, measureDroppableContainers]);

  return null;
}

export function Dropping({ children }: { children: ReactNode }) {
  const [held, setHeld] = useState<Held | null>(null);
  const sensors = useSensors(useSensor(PressSensor, { distance: 5 }));
  const isNarrow = useNarrow();

  return (
    <DndContext
      autoScroll={held?.kind === "lane" || isNarrow ? SCROLLS : false}
      onDragCancel={() => setHeld(null)}
      onDragEnd={(ends) => {
        setHeld(null);
        drop(ends);
      }}
      onDragStart={({ active }) => setHeld(heldOf(active))}
      sensors={sensors}
      {...LOOKS}
    >
      <FollowsCards />
      {children}
      <Floating>{held !== null && <Chip more={null} name={held.name} />}</Floating>
    </DndContext>
  );
}
