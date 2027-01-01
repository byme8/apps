import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { isMac } from "@nobs/ui-kit-web/platform";

import { NUMBERED } from "./lines";

type Pressed = Pick<
  KeyboardEvent,
  "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey" | "isComposing" | "keyCode"
>;

export type PickerKey =
  | { kind: "number"; number: number }
  | { kind: "step"; by: -1 | 1 }
  | { kind: "move"; by: -1 | 1 }
  | { kind: "pick" };

export function pickerKey(pressed: Pressed, mac = isMac): PickerKey | null {
  const { key, code, altKey, ctrlKey, metaKey, shiftKey } = pressed;
  const isCommand = mac ? metaKey && !ctrlKey : ctrlKey && !metaKey;
  const number = Number(/^Digit([1-9])$/.exec(code)?.[1] ?? 0);

  if (isOfInputMethod(pressed) || altKey || shiftKey) {
    return null;
  }

  if (isCommand) {
    return number >= 1 && number <= NUMBERED ? { kind: "number", number } : null;
  }

  if (ctrlKey || metaKey) {
    return null;
  }

  if (key === "ArrowUp" || key === "ArrowDown") {
    return { kind: "step", by: key === "ArrowUp" ? -1 : 1 };
  }

  if (key === "ArrowLeft" || key === "ArrowRight") {
    return { kind: "move", by: key === "ArrowLeft" ? -1 : 1 };
  }

  return key === "Enter" ? { kind: "pick" } : null;
}
