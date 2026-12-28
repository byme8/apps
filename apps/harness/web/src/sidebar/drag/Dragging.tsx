import {
  type Announcements,
  DndContext,
  type DragEndEvent,
  DragOverlay,
  type Modifier,
  pointerWithin,
  type UniqueIdentifier,
  useDndContext,
  useSensor,
  useSensors,
} from "@dnd-kit/core";
import { type ReactNode, useEffect } from "react";

import { intend, useListItem, useSeen } from "../../link/store";
import { move, moveGroup } from "../acts";
import { setDragged, useDragged } from "./dragged";
import { type Landing, landingOf } from "./landing";
import { namesOf, Preview } from "./Preview";
import { PressSensor } from "./PressSensor";

const BESIDE = 12;
const EDGE = 0.12;

type Ends = { active: { id: UniqueIdentifier }; over: { id: UniqueIdentifier } | null };

function nameOf(id: UniqueIdentifier): string {
  const item = useSeen.getState().listItems.get(String(id));

  return item ? namesOf(item).name : "";
}

function landingFor({ active, over }: Ends): Landing {
  const { listItems, listOrder: order, reach } = useSeen.getState();

  if (!over) {
    return { kind: "refuses" };
  }

  const from = { key: String(active.id), item: listItems.get(String(active.id)) };
  const to = { key: String(over.id), item: listItems.get(String(over.id)) };

  return landingOf(from, to, { reach, order });
}

function isTaken(ends: Ends): boolean {
  return ["takes", "reorders"].includes(landingFor(ends).kind);
}

const SPOKEN: Announcements = {
  onDragStart: () => undefined,
  onDragOver: ({ active, over }) => {
    const isOver = over !== null && isTaken({ active, over });

    return isOver ? `${nameOf(active.id)} is over ${nameOf(over.id)}` : undefined;
  },
  onDragEnd: (ends) => {
    return isTaken(ends) ? `${nameOf(ends.active.id)} was moved` : "Moving was cancelled";
  },
  onDragCancel: () => "Moving was cancelled",
};

const besidePointer: Modifier = ({ activatorEvent, activeNodeRect, transform }) => {
  if (!activeNodeRect || !(activatorEvent instanceof PointerEvent)) {
    return transform;
  }

  return {
    ...transform,
    x: transform.x + activatorEvent.clientX - activeNodeRect.left + BESIDE,
    y: transform.y + activatorEvent.clientY - activeNodeRect.top + BESIDE,
  };
};

function drop(ends: DragEndEvent): void {
  const { listItems } = useSeen.getState();
  const item = listItems.get(String(ends.active.id));
  const target = ends.over && listItems.get(String(ends.over.id));
  const landing = landingFor(ends);

  if (item?.kind === "thread" && landing.kind === "takes") {
    move(item.id, landing.place);
  } else if (item?.kind === "group" && target?.kind === "group" && landing.kind === "reorders") {
    moveGroup(item.group, { kind: "at", group: target.group });
  }

  intend({ kind: "weigh", thread: null });
}

function FollowsRows() {
  const order = useSeen((seen) => seen.listOrder);
  const { active, measureDroppableContainers } = useDndContext();
  const isDragging = active !== null;

  useEffect(() => {
    if (isDragging) {
      measureDroppableContainers([...order]);
    }
  }, [isDragging, measureDroppableContainers, order]);

  return null;
}

function Dragged({ id }: { id: string }) {
  const item = useListItem(id);

  return item && <Preview item={item} />;
}

const LOOKS = {
  accessibility: { announcements: SPOKEN, screenReaderInstructions: { draggable: "" } },
  autoScroll: {
    canScroll: (place: Element) => place.role === "tree",
    threshold: { x: 0, y: EDGE },
  },
  collisionDetection: pointerWithin,
};

const ANY_SIZE = { height: "auto", width: "auto" };

function start(id: string): void {
  const item = useSeen.getState().listItems.get(id);

  if (item?.kind === "thread") {
    intend({ kind: "weigh", thread: item.id });
  }
}

export function Dragging({ children }: { children: ReactNode }) {
  const dragged = useDragged(({ key }) => key);
  const sensors = useSensors(useSensor(PressSensor, { distance: 5 }));

  useEffect(() => () => setDragged(null), []);

  return (
    <DndContext
      onDragCancel={() => {
        setDragged(null);
        intend({ kind: "weigh", thread: null });
      }}
      onDragEnd={(ends) => {
        setDragged(null);
        drop(ends);
      }}
      onDragStart={({ active }) => {
        setDragged(String(active.id));
        start(String(active.id));
      }}
      sensors={sensors}
      {...LOOKS}
    >
      <FollowsRows />
      {children}
      <DragOverlay
        className="pointer-events-none"
        dropAnimation={null}
        modifiers={[besidePointer]}
        style={ANY_SIZE}
      >
        {dragged !== null && <Dragged id={dragged} />}
      </DragOverlay>
    </DndContext>
  );
}
