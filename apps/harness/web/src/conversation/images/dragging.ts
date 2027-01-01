import type { PointerEvent } from "react";

type Pressed = PointerEvent<HTMLElement>;

export function takeHold({ currentTarget, pointerId, pointerType, button }: Pressed): void {
  if (button === 0 && pointerType !== "touch") {
    currentTarget.setPointerCapture(pointerId);
  }
}

export function drag({ currentTarget, pointerId, movementX, movementY }: Pressed): void {
  if (currentTarget.hasPointerCapture(pointerId)) {
    currentTarget.parentElement?.scrollBy({
      left: -movementX,
      top: -movementY,
      behavior: "instant",
    });
  }
}
