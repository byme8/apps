import type { SensorProps } from "@dnd-kit/core";
import type { PointerEvent as ReactPointerEvent } from "react";

type Options = { distance: number };
type Phase = "pressed" | "dragging" | "ended";

let isUnderWay = false;

export function isDragging(): boolean {
  return isUnderWay;
}

const isFirst = ({ nativeEvent, currentTarget, target }: ReactPointerEvent): boolean => {
  const { isPrimary, button } = nativeEvent;

  return isPrimary && button === 0 && currentTarget.contains(target as Node);
};

export class PressSensor {
  public static activators = [{ eventName: "onPointerDown" as const, handler: isFirst }];

  public autoScrollEnabled = true;

  private phase: Phase = "pressed";

  private readonly pressed: PointerEvent;

  private readonly ended = new AbortController();

  public constructor(private readonly props: SensorProps<Options>) {
    const { signal } = this.ended;
    const inFront = { capture: true, signal };

    this.pressed = props.event as PointerEvent;
    document.addEventListener("pointermove", this.move, { ...inFront, passive: false });
    document.addEventListener("pointerup", this.release, inFront);
    document.addEventListener("pointercancel", this.cancel, inFront);
    document.addEventListener("visibilitychange", this.cancel, { signal });
    window.addEventListener("keydown", this.press, inFront);

    for (const event of ["blur", "pagehide", "resize"]) {
      window.addEventListener(event, this.cancel, { signal });
    }

    for (const event of ["dragstart", "contextmenu"]) {
      document.addEventListener(event, this.prevent, inFront);
    }

    props.onPending(props.active, { distance: props.options.distance }, this.start());
  }

  private start(): { x: number; y: number } {
    return { x: this.pressed.clientX, y: this.pressed.clientY };
  }

  private prevent = (event: Event): void => event.preventDefault();

  private move = (event: PointerEvent): void => {
    const { x, y } = this.start();

    if (event.pointerId !== this.pressed.pointerId) {
      return;
    }

    if ((event.buttons & 1) === 0) {
      this.cancel();

      return;
    }

    if (
      this.phase === "pressed" &&
      Math.hypot(event.clientX - x, event.clientY - y) > this.props.options.distance
    ) {
      this.phase = "dragging";
      isUnderWay = true;
      this.props.onStart(this.start());
    }

    if (this.phase === "dragging") {
      event.preventDefault();
      this.props.onMove({ x: event.clientX, y: event.clientY });
    }
  };

  private press = (event: KeyboardEvent): void => {
    if (event.key === "Escape" && this.phase === "dragging") {
      event.preventDefault();
      event.stopImmediatePropagation();
      this.cancel();
    }
  };

  private release = ({ pointerId }: PointerEvent): void => {
    if (pointerId === this.pressed.pointerId) {
      this.finish(false);
    }
  };

  private cancel = (): void => this.finish(true);

  private finish(isCancelled: boolean): void {
    const { active, onAbort, onCancel, onEnd } = this.props;
    const { phase } = this;

    if (phase === "ended") {
      return;
    }

    this.phase = "ended";
    isUnderWay = false;
    this.ended.abort();

    if (phase === "pressed") {
      onAbort(active);
      onCancel();

      return;
    }

    dropNextClick();

    if (isCancelled) {
      onCancel();
    } else {
      onEnd();
    }
  }
}

function dropNextClick(): void {
  const over = new AbortController();
  const inFront = { capture: true, signal: over.signal };

  const drop = (event: Event): void => {
    event.stopPropagation();
    over.abort();
  };

  document.addEventListener("click", drop, inFront);
  document.addEventListener("pointerdown", () => over.abort(), inFront);
}
