import { spendAction } from "./gate";

let before: HTMLElement | undefined;
let entered: Element | null = null;
let expected: HTMLIFrameElement | null = null;
let isTabbing = false;
let isAway = false;

function focusedFrame(): HTMLIFrameElement | null {
  const { activeElement } = document;

  return activeElement instanceof HTMLIFrameElement ? activeElement : null;
}

export function hasEntered(frame: HTMLIFrameElement): boolean {
  return entered === frame && document.activeElement === frame;
}

export function release(frame: HTMLIFrameElement): void {
  entered = null;

  if (document.activeElement === frame) {
    frame.blur();
    window.focus();
  }
}

export function pressedIn(frame: HTMLIFrameElement): void {
  if (document.activeElement !== frame || entered === frame) {
    return;
  }

  if (frame.matches(":active")) {
    entered = frame;
  } else {
    release(frame);
  }
}

export function passFocusTo(frame: HTMLIFrameElement): void {
  expected = frame;
  frame.focus();
  expected = null;
}

function look(): void {
  const frame = focusedFrame();

  if (!frame && isAway && document.hasFocus()) {
    window.focus();
  }

  if (!frame || entered === frame) {
    return;
  }

  const isPressed = frame.matches(":active");

  if (isPressed || isTabbing || frame === expected) {
    entered = frame;

    if (!isPressed) {
      spendAction();
    }
  } else {
    release(frame);
    before?.focus({ preventScroll: true });
  }
}

function overFrame({ target }: Event): void {
  if (target instanceof HTMLIFrameElement) {
    spendAction();
  }
}

export function guardFocus(): void {
  document.addEventListener("focusin", ({ target }) => {
    if (target instanceof HTMLElement && !(target instanceof HTMLIFrameElement)) {
      before = target;
    }
  });

  document.addEventListener(
    "keydown",
    ({ key }) => {
      isTabbing = key === "Tab";

      if (isTabbing) {
        setTimeout(() => (isTabbing = false));
      }
    },
    true,
  );

  document.addEventListener("pointerover", overFrame, true);
  document.addEventListener("wheel", overFrame, { capture: true, passive: true });

  window.addEventListener("focus", () => {
    entered = null;
    isAway = false;
  });

  window.addEventListener("blur", () => {
    isAway = true;
    look();
    queueMicrotask(look);
    setTimeout(look);
  });
}
