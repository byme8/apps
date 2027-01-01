export type Point = { x: number; y: number };

export type ZoomStep = "in" | "out" | "whole";

type Zoomed = {
  onPinch: (factor: number, at: Point) => void;
  onStep: (step: ZoomStep) => void;
};

type Gesture = Event & { scale: number; clientX: number; clientY: number };

const PER_PIXEL = 0.01;
const MOST_PIXELS = 25;
const LINE = 16;

const STEPS = new Map<string, ZoomStep>([
  ["+", "in"],
  ["=", "in"],
  ["-", "out"],
  ["_", "out"],
  ["0", "whole"],
]);

export function zoomStepOf(event: KeyboardEvent): ZoomStep | undefined {
  const { key, altKey, ctrlKey, metaKey } = event;
  const isMeant = ctrlKey !== metaKey && !altKey && !event.defaultPrevented;

  return isMeant ? STEPS.get(key) : undefined;
}

function factorOf({ deltaY, deltaMode }: WheelEvent): number {
  const pixels = deltaMode === WheelEvent.DOM_DELTA_PIXEL ? deltaY : deltaY * LINE;

  return Math.exp(-Math.min(MOST_PIXELS, Math.max(-MOST_PIXELS, pixels)) * PER_PIXEL);
}

export function followPinch(target: EventTarget, onPinch: Zoomed["onPinch"]): () => void {
  const listening = new AbortController();
  const options = { passive: false, signal: listening.signal };
  let scale = 1;

  const turn = (event: Event): void => {
    const wheel = event as WheelEvent;

    if ((wheel.ctrlKey || wheel.metaKey) && !wheel.defaultPrevented) {
      wheel.preventDefault();
      onPinch(factorOf(wheel), { x: wheel.clientX, y: wheel.clientY });
    }
  };

  const begin = (event: Event): void => {
    event.preventDefault();
    scale = 1;
  };

  const pinch = (event: Event): void => {
    const gesture = event as Gesture;

    gesture.preventDefault();
    onPinch(gesture.scale / scale, { x: gesture.clientX, y: gesture.clientY });
    ({ scale } = gesture);
  };

  target.addEventListener("wheel", turn, options);
  target.addEventListener("gesturestart", begin, options);
  target.addEventListener("gesturechange", pinch, options);

  return () => listening.abort();
}

export function followZoomKeys(target: EventTarget, onStep: Zoomed["onStep"]): () => void {
  const listening = new AbortController();

  const press = (event: Event): void => {
    const step = zoomStepOf(event as KeyboardEvent);

    if (step) {
      event.preventDefault();
      onStep(step);
    }
  };

  target.addEventListener("keydown", press, { signal: listening.signal });

  return () => listening.abort();
}
