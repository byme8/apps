import { invoke } from "@tauri-apps/api/core";
import type { MouseEvent as Press } from "react";

const MOVED = 4;
const isWindow = "__TAURI_INTERNALS__" in window;

let hasDragged = false;

function ask(command: "drag" | "zoom"): void {
  if (isWindow) {
    void invoke(command);
  }
}

function isTaken(target: EventTarget, drags: boolean): boolean {
  const button = target instanceof Element ? target.closest("button") : null;

  return button !== null && !(drags && button.hasAttribute("data-drags"));
}

export function hasJustDragged(): boolean {
  return hasDragged;
}

function press({ button, clientX, clientY, target }: Press): void {
  hasDragged = false;

  if (button !== 0 || isTaken(target, true)) {
    return;
  }

  const ended = new AbortController();
  const { signal } = ended;

  const move = (event: MouseEvent): void => {
    if (event.buttons === 0) {
      ended.abort();
    } else if (Math.hypot(event.clientX - clientX, event.clientY - clientY) > MOVED) {
      hasDragged = true;
      ended.abort();
      ask("drag");
    }
  };

  window.addEventListener("mousemove", move, { signal });
  window.addEventListener("mouseup", () => ended.abort(), { signal });
}

export const TITLE_BAR = {
  "data-title-bar": "",
  onDoubleClick: ({ target }: Press): void => {
    if (!isTaken(target, false)) {
      ask("zoom");
    }
  },
  onMouseDown: press,
};
