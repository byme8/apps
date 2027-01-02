import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { isMac } from "@nobs/ui-kit-web/platform";

import { intendFurther } from "../link/further";

const ON_TOP = ['[data-slot="select-popup"][data-open]', '[data-slot="alert-dialog-popup"]'].join(
  ",",
);

type Pressed = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">;

export function closes(pressed: Pressed, mac = isMac): boolean {
  const { key, ctrlKey, metaKey, altKey, shiftKey } = pressed;
  const isCommand = mac ? metaKey && !ctrlKey : ctrlKey && !metaKey;

  if (altKey || shiftKey) {
    return false;
  }

  return isCommand ? key.toLowerCase() === "w" : key === "Escape" && !metaKey && !ctrlKey;
}

function press(event: KeyboardEvent): void {
  const isElsewhere = isOfInputMethod(event) || document.querySelector(ON_TOP) !== null;

  if (closes(event) && !(event.key === "Escape" && isElsewhere)) {
    event.preventDefault();
    intendFurther({ kind: "closeWindow" });
  }
}

export function followKeys(): void {
  document.addEventListener("keydown", press, true);
  document.addEventListener("contextmenu", (event) => event.preventDefault());
}
