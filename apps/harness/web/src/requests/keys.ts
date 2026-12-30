import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { isMac } from "@nobs/ui-kit-web/platform";

type Pressed = Pick<
  KeyboardEvent,
  "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey" | "isComposing" | "keyCode"
>;

type Entered = Pick<KeyboardEvent, "key" | "shiftKey" | "isComposing" | "keyCode">;
type Commanded = Entered & Pick<KeyboardEvent, "metaKey" | "ctrlKey">;

const STEPS: Record<string, -1 | 1> = { ArrowUp: -1, ArrowLeft: -1, ArrowDown: 1, ArrowRight: 1 };

export function digitOf(event: Pressed, isTyping: boolean): number | undefined {
  const { key, code, altKey, ctrlKey, metaKey, shiftKey } = event;

  if (isOfInputMethod(event) || ctrlKey || metaKey || shiftKey || altKey !== isTyping) {
    return undefined;
  }

  const digit = isTyping ? /^Digit([1-9])$/.exec(code)?.[1] : /^[1-9]$/.exec(key)?.[0];

  return digit === undefined ? undefined : Number(digit);
}

export function stepOf(key: string): -1 | 1 | undefined {
  return STEPS[key];
}

export function isEnter(event: Entered): boolean {
  return event.key === "Enter" && !event.shiftKey && !isOfInputMethod(event);
}

export function isCommandEnter(event: Commanded): boolean {
  return isEnter(event) && (isMac ? event.metaKey : event.ctrlKey);
}

export function digitWhileTyping(digit: number): string {
  return navigator.platform.startsWith("Mac") ? `\u2325${digit}` : `Alt+${digit}`;
}
