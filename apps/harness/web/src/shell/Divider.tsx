import { type PointerEvent, useState } from "react";

export const LEAST = 208;
export const USUAL = 256;
export const LEFT_BESIDE = 360;

type DividerProps = {
  width: number;
  onMove: (width: number) => void;
  onWidth: (width: number) => void;
};

function widest(): number {
  return Math.max(LEAST, window.innerWidth - LEFT_BESIDE);
}

export function fitted(width: number, most = widest()): number {
  return Math.round(Math.min(Math.max(width, LEAST), most));
}

const LINE = [
  "group/divider relative z-10 w-px shrink-0 cursor-col-resize touch-none bg-border",
  "after:absolute after:inset-y-0 after:-left-1 after:w-2.25",
  "hover:bg-ring data-dragging:bg-ring",
].join(" ");

export function Divider({ width, onMove, onWidth }: DividerProps) {
  const [grip, setGrip] = useState<{ offset: number; from: number } | null>(null);
  const at = ({ clientX }: PointerEvent): number => fitted(clientX - (grip?.offset ?? 0));

  return (
    <div
      aria-label="Width of the sidebar"
      aria-orientation="vertical"
      aria-valuemin={LEAST}
      aria-valuenow={width}
      className={LINE}
      data-dragging={grip === null ? undefined : ""}
      onDoubleClick={() => onWidth(USUAL)}
      onLostPointerCapture={() => setGrip(null)}
      onPointerDown={(event) => {
        if (event.button === 0) {
          event.preventDefault();
          event.currentTarget.setPointerCapture(event.pointerId);
          setGrip({ offset: event.clientX - fitted(width), from: width });
        }
      }}
      onPointerMove={(event) => grip !== null && onMove(at(event))}
      onPointerUp={(event) => {
        if (grip !== null && at(event) !== grip.from) {
          onWidth(at(event));
        }
      }}
      role="separator"
    >
      {grip !== null && <div className="fixed inset-0 z-[200] cursor-col-resize" />}
    </div>
  );
}
