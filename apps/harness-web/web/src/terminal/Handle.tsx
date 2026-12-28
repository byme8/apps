import { type PointerEvent, useState } from "react";

import { fitted, LEAST, USUAL_SHARE } from "./height";

type Grip = { offset: number; from: number };

type HandleProps = {
  height: number | null;
  onMove: (height: number) => void;
  onHeight: (height: number) => void;
};

const LINE = [
  "group/handle absolute inset-x-0 -top-px z-10 h-px cursor-row-resize touch-none",
  "after:absolute after:inset-x-0 after:-top-1 after:h-1.5",
  "hover:bg-ring data-dragging:bg-ring",
].join(" ");

function panelOf({ currentTarget }: { currentTarget: HTMLElement }) {
  const panel = currentTarget.parentElement ?? currentTarget;
  const { top, bottom, height } = panel.getBoundingClientRect();

  return { top, bottom, height, room: panel.parentElement?.clientHeight ?? 0 };
}

function useGrip({ onMove, onHeight }: Omit<HandleProps, "height">) {
  const [grip, setGrip] = useState<Grip | null>(null);

  const at = (event: PointerEvent<HTMLElement>): number => {
    const { bottom, room } = panelOf(event);

    return fitted(bottom - event.clientY + (grip?.offset ?? 0), room);
  };

  const take = (event: PointerEvent<HTMLElement>): void => {
    if (event.button === 0) {
      const { top, height } = panelOf(event);

      event.preventDefault();
      event.currentTarget.setPointerCapture(event.pointerId);
      setGrip({ offset: event.clientY - top, from: Math.round(height) });
    }
  };

  return {
    isHeld: grip !== null,
    follow: {
      onLostPointerCapture: () => setGrip(null),
      onPointerDown: take,
      onPointerMove: (event: PointerEvent<HTMLElement>) => grip !== null && onMove(at(event)),
      onPointerUp: (event: PointerEvent<HTMLElement>) => {
        if (grip !== null && at(event) !== grip.from) {
          onHeight(at(event));
        }
      },
    },
  };
}

export function Handle({ height, onMove, onHeight }: HandleProps) {
  const { isHeld, follow } = useGrip({ onMove, onHeight });

  return (
    <div
      aria-label="Height of the terminal"
      aria-orientation="horizontal"
      aria-valuemin={LEAST}
      aria-valuenow={height ?? undefined}
      className={LINE}
      data-dragging={isHeld ? "" : undefined}
      onDoubleClick={(event) => {
        const { room } = panelOf(event);

        onHeight(fitted(room * USUAL_SHARE, room));
      }}
      role="separator"
      {...follow}
    >
      {isHeld && <div className="fixed inset-0 z-[200] cursor-row-resize" />}
    </div>
  );
}
