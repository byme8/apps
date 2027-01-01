import { type RefObject, useEffectEvent, useLayoutEffect, useRef, useState } from "react";

import type { Point, ZoomStep } from "./gestures";
import { stepFrom, withinZoom } from "./levels";

type Held = { at: Point; x: number; y: number };

export type Moved = { content: HTMLElement; from: number; to: number; y: number };

export type Zoom = {
  level: number;
  scroller: RefObject<HTMLDivElement | null>;
  content: RefObject<HTMLDivElement | null>;
  pinch: (factor: number, at: Point) => void;
  step: (step: ZoomStep) => void;
};

function centreOf(scroller: HTMLElement): Point {
  const { left, top, width, height } = scroller.getBoundingClientRect();

  return { x: left + width / 2, y: top + height / 2 };
}

function hold(content: HTMLElement, at: Point): Held {
  const { left, top, width, height } = content.getBoundingClientRect();

  return { at, x: (at.x - left) / width, y: (at.y - top) / height };
}

function putBack(scroller: HTMLElement, content: HTMLElement, { at, x, y }: Held): void {
  const { left, top, width, height } = content.getBoundingClientRect();

  scroller.scrollLeft += left + x * width - at.x;
  scroller.scrollTop += top + y * height - at.y;
}

export function useZoom(onMoved?: (moved: Moved) => void): Zoom {
  const [level, setLevel] = useState(1);
  const scroller = useRef<HTMLDivElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const held = useRef<Held | null>(null);
  const before = useRef(level);
  const tell = useEffectEvent((moved: Moved) => onMoved?.(moved));

  useLayoutEffect(() => {
    const from = before.current;
    const { current: point } = held;

    before.current = level;
    held.current = null;

    if (from !== level && point && scroller.current && content.current) {
      putBack(scroller.current, content.current, point);

      const y = point.at.y - content.current.getBoundingClientRect().top;

      tell({ content: content.current, from, to: level, y });
    }
  }, [level]);

  const change = (next: (level: number) => number, at?: Point): void => {
    if (scroller.current && content.current) {
      held.current = hold(content.current, at ?? centreOf(scroller.current));
      setLevel(next);
    }
  };

  return {
    level,
    scroller,
    content,
    pinch: (factor, at) => change((now) => withinZoom(now * factor), at),
    step: (step) => change((now) => stepFrom(now, step)),
  };
}
