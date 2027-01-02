import type { MouseEvent } from "react";

export type Left = "message" | "answer" | "panel" | null;
type Field = "message" | "answer" | "newTask";
type Moved = { left: Left; takesFocus: boolean };

const TYPED_IN = "input, textarea, select, [contenteditable]:not([contenteditable='false'])";
const PANEL = "[data-requests]";
const HEAD = "[data-request-head]";

const fields: Record<Field, HTMLTextAreaElement | null> = {
  message: null,
  answer: null,
  newTask: null,
};

let moved: Moved | null = null;

export function hold(field: Field, held: HTMLTextAreaElement | null): void {
  fields[field] = held;
}

export function isTypedIn(element: Element | null): boolean {
  return element?.matches(TYPED_IN) ?? false;
}

export function isAnswerField(element: Element | null): boolean {
  return element !== null && element === fields.answer;
}

export function isCommented(): boolean {
  return document.activeElement?.matches("[data-comment]") ?? false;
}

export function whereFocusIs(): Left {
  const focused = document.activeElement;

  if (isAnswerField(focused)) {
    return "answer";
  }

  if (focused && focused === fields.message) {
    return "message";
  }

  return focused?.closest(PANEL) ? "panel" : null;
}

export function focusField(): void {
  (fields.newTask ?? fields.answer ?? fields.message)?.focus();
}

export function focusFieldAfterKey({ detail }: MouseEvent): void {
  if (detail === 0) {
    focusField();
  }
}

export function keepFocus(event: MouseEvent): void {
  event.preventDefault();
}

export function willMove(takesFocus: boolean): void {
  moved = {
    left: moved?.left ?? whereFocusIs(),
    takesFocus: takesFocus || (moved?.takesFocus ?? false),
  };
}

export function startFocus(): void {
  focusField();
  willMove(false);
}

export function settleFocus(): void {
  if (!moved) {
    return;
  }

  const { left, takesFocus } = moved;
  const focused = document.activeElement;
  const isLost = focused === null || focused === document.body;

  moved = null;

  if (fields.newTask) {
    return;
  }

  if (fields.answer) {
    if (takesFocus || left === "answer" || left === "message") {
      fields.answer.focus();
    }
  } else if (left === "answer" || (takesFocus && !isTypedIn(focused))) {
    fields.message?.focus();
  } else if (left === "panel" && isLost) {
    (document.querySelector<HTMLElement>(HEAD) ?? fields.message)?.focus();
  }
}
