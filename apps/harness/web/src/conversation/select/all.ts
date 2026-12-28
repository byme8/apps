import { diffAround, isField } from "./ends";

const TEXT = ".readable";
const PRESSED = "button, [role='button']";

let pressed: HTMLElement | null = null;

export function pressedText(): HTMLElement | null {
  return pressed?.isConnected ? pressed : null;
}

function press({ button, target }: PointerEvent): void {
  if (button !== 0) {
    return;
  }

  const element = target instanceof Element && !diffAround(target) ? target : null;

  pressed = element?.closest(PRESSED) ? null : (element?.closest<HTMLElement>(TEXT) ?? null);
}

function takeAll(event: KeyboardEvent, field: HTMLElement | undefined): void {
  const isAll = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "a";
  const active = document.activeElement;

  if (!isAll || event.altKey || event.defaultPrevented || isField(active)) {
    return;
  }

  const text = pressedText();

  event.preventDefault();

  if (text) {
    getSelection()?.selectAllChildren(text);
  } else if (active === document.body && isField(field ?? null)) {
    field?.focus({ preventScroll: true });
    (field as HTMLTextAreaElement).select();
  }
}

export function followTakeAll(lastField: () => HTMLElement | undefined): () => void {
  const hear = (event: KeyboardEvent): void => takeAll(event, lastField());

  document.addEventListener("pointerdown", press, true);
  document.addEventListener("keydown", hear, true);

  return () => {
    document.removeEventListener("pointerdown", press, true);
    document.removeEventListener("keydown", hear, true);
  };
}
