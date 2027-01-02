import { DragOverlay, type Modifier } from "@dnd-kit/core";
import type { ReactNode } from "react";

const BESIDE = 12;
const ANY_SIZE = { height: "auto", width: "auto" };

const CHIP = [
  "flex w-max max-w-64 items-center gap-2 rounded-md border border-border bg-popover px-2 py-1",
  "text-popover-foreground text-small shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)]",
].join(" ");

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

export function Chip({ name, more }: { name: string; more: string | null }) {
  return (
    <div className={CHIP} data-testid="dragged">
      <span className="truncate font-medium">{name}</span>
      {more !== null && <span className="shrink-0 text-muted-foreground">{more}</span>}
    </div>
  );
}

export function Floating({ children }: { children: ReactNode }) {
  return (
    <DragOverlay
      className="pointer-events-none"
      dropAnimation={null}
      modifiers={[besidePointer]}
      style={ANY_SIZE}
    >
      {children}
    </DragOverlay>
  );
}
