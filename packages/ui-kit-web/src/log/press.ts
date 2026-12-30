import { type KeyboardEvent, type MouseEvent, type PointerEvent, useRef } from "react";

const DRAG_PX = 4;

export function usePress(onPress: () => void) {
  const from = useRef({ x: 0, y: 0 });

  return {
    onPointerDown: ({ clientX, clientY }: PointerEvent) => {
      from.current = { x: clientX, y: clientY };
    },
    onClick: ({ clientX, clientY, detail }: MouseEvent) => {
      const { x, y } = from.current;
      const isDrag = detail > 0 && Math.hypot(clientX - x, clientY - y) > DRAG_PX;

      if (!isDrag || getSelection()?.type !== "Range") {
        onPress();
      }
    },
    onKeyDown: (event: KeyboardEvent) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        onPress();
      }
    },
  };
}
