import { cn } from "@nobs/ui-kit-web/cn";
import { useZoom, type Zoom } from "@nobs/ui-kit-web/zoom";
import { ZoomButtons } from "@nobs/ui-kit-web/zoom-buttons";
import {
  followPinch,
  followZoomKeys,
  type Point,
  type ZoomStep,
} from "@nobs/ui-kit-web/zoom-gestures";
import { type MouseEvent, useEffect, useEffectEvent, useState } from "react";

import { drag, takeHold } from "./dragging";

const ON_DOUBLE_CLICK = 2;
const HELD = "cursor-grab active:cursor-grabbing";

const UNMEASURED = "max-h-[calc(100vh-7rem)] max-w-[calc(100vw-5rem)]";

const BUTTONS = [
  "fixed bottom-4 left-1/2 -translate-x-1/2 rounded-[var(--radius-card)] border border-border",
  "bg-popover p-0.5 shadow-lg",
].join(" ");

type Size = { width: number; height: number };

function widthOf({ width, height }: Size, level: number): string {
  const byHeight = `(100vh - 7rem) * ${String(width / height)}`;

  return `calc(min(${String(width)}px, 100vw - 5rem, ${byHeight}) * ${String(level)})`;
}

function usePictureZoom(): Zoom {
  const zoom = useZoom();
  const onPinch = useEffectEvent((factor: number, at: Point) => zoom.pinch(factor, at));
  const onStep = useEffectEvent((to: ZoomStep) => zoom.step(to));

  useEffect(() => {
    const endPinch = followPinch(document, (factor, at) => onPinch(factor, at));
    const endKeys = followZoomKeys(document, (to) => onStep(to));

    return () => {
      endPinch();
      endKeys();
    };
  }, []);

  return zoom;
}

function Sized({ address, name, level }: { address: string; name: string; level: number }) {
  const [size, setSize] = useState<Size | null>(null);

  return (
    <img
      alt={name}
      className={cn("block rounded-lg", size ? "h-auto max-w-none" : UNMEASURED)}
      draggable={false}
      onLoad={({ currentTarget: { naturalWidth: width, naturalHeight: height } }) => {
        setSize({ width, height });
      }}
      src={address}
      style={size ? { width: widthOf(size, level) } : undefined}
    />
  );
}

type ZoomedPictureProps = { address: string; name: string; onClose: () => void };

export function ZoomedPicture({ address, name, onClose }: ZoomedPictureProps) {
  const { level, scroller, content, pinch, step } = usePictureZoom();
  const isLarger = level > 1;

  const toggle = ({ clientX, clientY }: MouseEvent): void => {
    if (isLarger) {
      step("whole");
    } else {
      pinch(ON_DOUBLE_CLICK, { x: clientX, y: clientY });
    }
  };

  return (
    <>
      <div
        className="absolute inset-0 flex overflow-auto"
        onClick={({ target, currentTarget }) => target === currentTarget && onClose()}
        ref={scroller}
      >
        <div
          className={cn("m-auto shrink-0", isLarger ? HELD : "cursor-zoom-in")}
          onDoubleClick={toggle}
          onPointerDown={takeHold}
          onPointerMove={drag}
          ref={content}
        >
          <Sized address={address} level={level} name={name} />
        </div>
      </div>
      <ZoomButtons className={BUTTONS} level={level} onStep={step} />
    </>
  );
}
