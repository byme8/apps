import {
  type CSSProperties,
  type PointerEvent,
  type ReactNode,
  type RefObject,
  useState,
} from "react";

import { intend, useSeen } from "../link/store";
import { fitted, LEAST, USUAL } from "./width";

type Grip = { offset: number; from: number };

type HandleProps = {
  width: number;
  onMove: (width: number) => void;
  onWidth: (width: number) => void;
};

const PANEL = [
  "absolute inset-y-0 right-0 z-30 flex shrink-0 flex-col border-border",
  "w-[clamp(min(320px,100%),var(--wanted),100%)]",
  "border-l bg-background shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] outline-none",
  "@min-[56rem]:relative @min-[56rem]:shadow-none",
  "@min-[56rem]:w-[clamp(320px,var(--wanted),100%_-_360px)]",
].join(" ");

const LINE = [
  "absolute inset-y-0 -left-px z-10 w-px cursor-col-resize touch-none",
  "after:absolute after:inset-y-0 after:-left-1 after:w-2.25",
  "hover:bg-ring data-dragging:bg-ring",
].join(" ");

function boundsOf({ currentTarget }: { currentTarget: HTMLElement }) {
  const panel = currentTarget.parentElement ?? currentTarget;
  const { left, right, width } = panel.getBoundingClientRect();

  return { left, right, width, room: panel.parentElement?.clientWidth ?? 0 };
}

function Handle({ width, onMove, onWidth }: HandleProps) {
  const [grip, setGrip] = useState<Grip | null>(null);

  const at = (event: PointerEvent<HTMLElement>): number => {
    const { right, room } = boundsOf(event);

    return fitted(right - event.clientX + (grip?.offset ?? 0), room);
  };

  return (
    <div
      aria-label="Width of the panel"
      aria-orientation="vertical"
      aria-valuemin={LEAST}
      aria-valuenow={width}
      className={LINE}
      data-dragging={grip === null ? undefined : ""}
      onDoubleClick={() => onWidth(USUAL)}
      onLostPointerCapture={() => setGrip(null)}
      onPointerDown={(event) => {
        if (event.button === 0) {
          const bounds = boundsOf(event);

          event.preventDefault();
          event.currentTarget.setPointerCapture(event.pointerId);
          setGrip({ offset: event.clientX - bounds.left, from: Math.round(bounds.width) });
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

type SidePanelProps = {
  label: string;
  root: RefObject<HTMLElement | null>;
  children: ReactNode;
};

export function SidePanel({ label, root, children }: SidePanelProps) {
  const kept = useSeen((seen) => seen.sidePanelWidth);
  const [moved, setMoved] = useState<number | null>(null);
  const width = moved ?? kept ?? USUAL;

  const settle = (wanted: number): void => {
    setMoved(wanted);
    intend({ kind: "sidePanelWidth", width: wanted });
  };

  return (
    <aside
      aria-label={label}
      className={PANEL}
      data-side-panel=""
      ref={root}
      style={{ "--wanted": `${width}px` } as CSSProperties}
    >
      <Handle onMove={setMoved} onWidth={settle} width={width} />
      {children}
    </aside>
  );
}
