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
import { Chip, Floating } from "../sidebar/drag/Floating";
import { PressSensor } from "../sidebar/drag/PressSensor";
import { finish } from "./acts";

const CANCELLED = "Moving was cancelled";

function titleOf(id: UniqueIdentifier): string {
  return useSeen.getState().board.find(({ thread }) => thread === id)?.title ?? "";
}

const SPOKEN: Announcements = {
  onDragStart: () => undefined,
  onDragOver: ({ active, over }) => (over ? `${titleOf(active.id)} is over Done` : undefined),
  onDragEnd: ({ active, over }) => (over ? `${titleOf(active.id)} is done` : CANCELLED),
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
        setDragged(null);

        if (over) {
          finish(Number(active.id));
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
