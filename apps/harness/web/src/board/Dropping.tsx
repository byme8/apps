import {
  type Announcements,
  DndContext,
  pointerWithin,
  type UniqueIdentifier,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import { type ReactNode, useState } from "react";

import { useSeen } from "../link/store";
import type { BoardPlace } from "../link/types";
import { Chip, Floating } from "../sidebar/drag/Floating";
import { PressSensor } from "../sidebar/drag/PressSensor";
import { moveTo } from "./acts";
import { nameOfColumn, PLACES } from "./words";

const CANCELLED = "Moving was cancelled";

function titleOf(id: UniqueIdentifier): string {
  return useSeen.getState().board.find(({ thread }) => thread === id)?.title ?? "";
}

function placeAt(id: UniqueIdentifier | undefined): BoardPlace | undefined {
  return PLACES.find((place) => place === id);
}

function nameAt(id: UniqueIdentifier): string {
  const place = placeAt(id);

  return place ? nameOfColumn(place) : "";
}

const SPOKEN: Announcements = {
  onDragStart: () => undefined,
  onDragOver: ({ active, over }) =>
    over ? `${titleOf(active.id)} is over ${nameAt(over.id)}` : undefined,
  onDragEnd: ({ active, over }) =>
    over ? `${titleOf(active.id)} was moved to ${nameAt(over.id)}` : CANCELLED,
  onDragCancel: () => CANCELLED,
};

const LOOKS = {
  accessibility: { announcements: SPOKEN, screenReaderInstructions: { draggable: "" } },
  autoScroll: false,
  collisionDetection: pointerWithin,
};

export function Dropping({ children }: { children: ReactNode }) {
  const [dragged, setDragged] = useState<string | null>(null);
  const sensors = useSensors(useSensor(PressSensor, { distance: 5 }));

  return (
    <DndContext
      onDragCancel={() => setDragged(null)}
      onDragEnd={({ active, over }) => {
        const to = placeAt(over?.id);

        setDragged(null);

        if (to) {
          moveTo(Number(active.id), to);
        }
      }}
      onDragStart={({ active }) => setDragged(titleOf(active.id))}
      sensors={sensors}
      {...LOOKS}
    >
      {children}
      <Floating>{dragged !== null && <Chip more={null} name={dragged} />}</Floating>
    </DndContext>
  );
}
