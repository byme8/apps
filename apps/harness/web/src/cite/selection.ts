import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { hasPopup } from "@nobs/ui-kit-web/place";
import { isMac } from "@nobs/ui-kit-web/platform";
import { useSyncExternalStore } from "react";
import { create } from "zustand";

import { useSeen } from "../link/store";
import { type Anchor, anchorAt, around, type Box, beside, type Point, shownRects } from "./bounds";
import { type Target, targetNow } from "./target";

type Released = { target: Target; anchor: Anchor };
type Opened = { target: Target; near: Box };
type Citing = { released: Released | null; opened: Opened | null };

const OWN = "[data-cite]";
const FIELD = "cited";
const LOOK_AGAIN_MS = 100;

let isPressed = false;
let hasChanged = false;

export const useCiting = create<Citing>()(() => ({ released: null, opened: null }));

export function hide(): void {
  if (useCiting.getState().released) {
    useCiting.setState({ released: null });
  }
}

function boundsOf({ range }: Target): Box | null {
  return around(shownRects(range));
}

function release(point: Point): void {
  const target = hasChanged ? targetNow() : undefined;
  const box = target && boundsOf(target);

  useCiting.setState({ released: box ? { target, anchor: anchorAt(point, box) } : null });
}

function boundsAfterScroll(target: Target): Box | null {
  const { startContainer: start } = target.range;
  const line = start instanceof Element ? start : start.parentElement;

  line?.scrollIntoView({ block: "nearest" });

  return boundsOf(target);
}

export function openField(): boolean {
  const target = hasPopup() || useSeen.getState().dialog ? undefined : targetNow();
  const near = target && (boundsOf(target) ?? boundsAfterScroll(target));

  if (!near) {
    return false;
  }

  CSS.highlights.set(FIELD, new Highlight(target.range));
  useCiting.setState({ released: null, opened: { target, near } });

  return true;
}

export function closeField(): void {
  CSS.highlights.delete(FIELD);
  useCiting.setState({ opened: null });
}

function isOwn(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest(OWN) !== null;
}

function isOnSelected({ clientX: x, clientY: y }: MouseEvent): boolean {
  const target = targetNow();

  return (
    target !== undefined &&
    shownRects(target.range).some((box) => {
      return x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;
    })
  );
}

function pressDown(event: PointerEvent): void {
  if (!isOwn(event.target) && event.button !== 1) {
    isPressed = event.button === 0;
    hasChanged = false;
    hide();
  }
}

function mouseDown(event: MouseEvent): void {
  if (event.button === 1 && isOnSelected(event)) {
    event.preventDefault();
    event.stopPropagation();
    openField();
  }
}

function letGo({ button, clientX: x, clientY: y }: MouseEvent): void {
  if (button === 0 && isPressed) {
    isPressed = false;
    setTimeout(() => release({ x, y }));
  }
}

function isSame({ range, what }: Target, now: Target | undefined): boolean {
  return (
    now !== undefined &&
    now.what.text === what.text &&
    now.range.startContainer === range.startContainer &&
    now.range.startOffset === range.startOffset
  );
}

function changed(): void {
  const { released } = useCiting.getState();

  hasChanged = true;

  if (released && !isPressed && !isSame(released.target, targetNow())) {
    hide();
  }
}

function press(event: KeyboardEvent): void {
  const { key, code, altKey, ctrlKey, metaKey, shiftKey } = event;
  const isCommand = isMac ? metaKey && !ctrlKey : ctrlKey && !metaKey;
  const isLetter = key.toLowerCase() === "k" || (code === "KeyK" && !/^[ -~]$/.test(key));

  if (key === "Escape") {
    if (!isOfInputMethod(event)) {
      hide();
    }
  } else if (isCommand && isLetter && !altKey && !shiftKey && openField()) {
    event.preventDefault();
    event.stopPropagation();
  }
}

export function followCiting(): () => void {
  const ended = new AbortController();
  const { signal } = ended;
  const first = { capture: true, signal };

  document.addEventListener("pointerdown", pressDown, first);
  document.addEventListener("mousedown", mouseDown, first);
  document.addEventListener("contextmenu", hide, first);
  document.addEventListener("keydown", press, first);
  document.addEventListener("selectionchange", changed, { signal });
  window.addEventListener("mouseup", letGo, { signal });

  return () => {
    ended.abort();
    isPressed = false;
    useCiting.setState({ released: null });
    closeField();
  };
}

function whenItMoves(tell: () => void): () => void {
  const ended = new AbortController();
  const { signal } = ended;
  const looking = setInterval(tell, LOOK_AGAIN_MS);

  document.addEventListener("scroll", tell, { capture: true, signal });
  window.addEventListener("resize", tell, { signal });

  return () => {
    clearInterval(looking);
    ended.abort();
  };
}

export function useChipPlace({ target, anchor }: Released): Point | null {
  const told = useSyncExternalStore(whenItMoves, () => {
    const box = boundsOf(target);

    return JSON.stringify(box && beside(anchor, box));
  });

  return JSON.parse(told) as Point | null;
}
