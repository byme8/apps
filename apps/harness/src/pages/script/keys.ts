import { isOfInputMethod } from "../../../../../packages/ui-kit-web/src/inputMethod";
import { tell } from "./tell";

const KEPT_FROM_THE_WINDOW = ["q", "r", "w"];
const WITH_CONTROL = ["Tab", "PageDown", "PageUp", "`"];

function letterOf({ key, code }: KeyboardEvent): string {
  return (/^[a-z]$/i.test(key) ? key : code.replace("Key", "")).toLowerCase();
}

function isForHarness(event: KeyboardEvent): boolean {
  const { key, code, altKey, ctrlKey, metaKey, shiftKey } = event;

  if (altKey || (ctrlKey && metaKey)) {
    return false;
  }

  if (!ctrlKey && !metaKey) {
    return key === "Escape" && !shiftKey;
  }

  const isWithControl = WITH_CONTROL.includes(key) || code === "Backquote";
  const letter = letterOf(event);

  return (ctrlKey && isWithControl) || key === "," || letter === "b" || (letter === "u" && !shiftKey);
}

function keep(event: KeyboardEvent): void {
  if (event.metaKey && KEPT_FROM_THE_WINDOW.includes(letterOf(event))) {
    event.preventDefault();
    event.stopImmediatePropagation();
  }
}

function pass(event: KeyboardEvent): void {
  if (event.defaultPrevented || isOfInputMethod(event) || !isForHarness(event)) {
    return;
  }

  const { key, code, ctrlKey: ctrl, metaKey: meta, shiftKey: shift, altKey: alt } = event;

  event.preventDefault();
  tell({ kind: "key", key, code, ctrl, meta, shift, alt });
}

export function followKeys(): void {
  window.addEventListener("keydown", keep, true);
  window.addEventListener("keydown", pass);
  window.addEventListener("pointerdown", () => tell({ kind: "pressed" }), true);
}
