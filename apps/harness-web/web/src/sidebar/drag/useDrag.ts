import { useDraggable, useDroppable } from "@dnd-kit/core";

import { useSeen } from "../../link/store";
import { isSearching } from "../search/typed";
import { landingOf, lookOfLanding } from "./landing";

export function useDrag(key: string) {
  const isFixed = useSeen((seen) => {
    return key.startsWith("f:") || (key.startsWith("t:") && isSearching(seen));
  });

  const { active, listeners, setNodeRef: setSource } = useDraggable({ id: key, disabled: isFixed });
  const { isOver, setNodeRef: setTarget } = useDroppable({ id: key });
  const dragged = active === null ? null : String(active.id);

  const landing = useSeen(({ listItems, listOrder: order, reach }) => {
    if (dragged === null) {
      return "";
    }

    const from = { key: dragged, item: listItems.get(dragged) };

    return lookOfLanding(
      landingOf(from, { key, item: listItems.get(key) }, { reach, order }),
      isOver,
    );
  });

  const setRow = (row: HTMLElement | null): void => {
    setSource(row);
    setTarget(row);
  };

  return { isDragging: dragged !== null, landing, listeners, setRow };
}
