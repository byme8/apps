import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";

import { rewriteLine } from "./editing";

type Command = Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">;

const PAGE = 8;

export const IS_MAC = globalThis.navigator?.platform.startsWith("Mac") ?? false;
const TYPED_IN_LATIN = /^[ -~]$/;
const PAGES: Record<string, "backward" | "forward"> = { PageUp: "backward", PageDown: "forward" };

let refusedUntil = 0;
let isHeldDown = false;

export function refuseEnter(ms: number): void {
  refusedUntil = performance.now() + ms;
}

export function isEnterRefused({ repeat }: Pick<KeyboardEvent, "repeat">): boolean {
  isHeldDown = performance.now() < refusedUntil || (repeat && isHeldDown);

  return isHeldDown;
}

export function lineAct(pressed: Command, isMac = IS_MAC): "copy" | "cut" | null {
  const { key, code, altKey, ctrlKey, metaKey, shiftKey } = pressed;
  const isCommand = isMac ? metaKey && !ctrlKey : ctrlKey && !metaKey;
  const letter = (TYPED_IN_LATIN.test(key) ? key : code.replace("Key", "")).toLowerCase();

  if (!isCommand || altKey || shiftKey) {
    return null;
  }

  return letter === "c" ? "copy" : (letter === "x" && "cut") || null;
}

export function lineAt(text: string, caret: number) {
  const start = text.lastIndexOf("\n", caret - 1) + 1;
  const next = text.indexOf("\n", caret);
  const end = next < 0 ? text.length : next;
  const taken = next < 0 ? { start: Math.max(0, start - 1), end } : { start, end: end + 1 };

  return { copied: `${text.slice(start, end)}\n`, taken };
}

function onLineKey(event: KeyboardEvent, field: HTMLTextAreaElement): boolean {
  const act = lineAct(event);
  const { selectionStart: caret, selectionEnd, value } = field;

  if (act === null || caret !== selectionEnd || value === "") {
    return false;
  }

  const { copied, taken } = lineAt(value, caret);

  rewriteLine(field, { copied, taken, isCut: act === "cut" });

  return true;
}

function onPageKey(event: KeyboardEvent): boolean {
  const direction = PAGES[event.key];

  if (!direction || event.altKey || event.ctrlKey || event.metaKey) {
    return false;
  }

  for (let line = 0; line < PAGE; line += 1) {
    getSelection()?.modify(event.shiftKey ? "extend" : "move", direction, "line");
  }

  return true;
}

export type Typing = { onEnter: () => void; onKey?: (event: KeyboardEvent) => boolean };

export function pressIn(
  field: HTMLTextAreaElement,
  event: KeyboardEvent,
  { onEnter, onKey }: Typing,
): void {
  if (isOfInputMethod(event)) {
    return;
  }

  if (onKey?.(event)) {
    event.preventDefault();
  } else if (event.key === "Enter" && !event.shiftKey) {
    event.preventDefault();

    if (!isEnterRefused(event)) {
      onEnter();
    }
  } else if (onLineKey(event, field) || onPageKey(event)) {
    event.preventDefault();
  }
}
