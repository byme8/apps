import { useSeen } from "../../link/store";
import { focusField } from "../../requests/focus";
import { isField } from "./ends";
import { selectedText } from "./text";

const SHELL = "[data-shell]";

let field: HTMLElement | undefined;

function hold(focused: Element): void {
  if (isField(focused)) {
    field = focused.closest(SHELL) ? undefined : focused;
  }
}

export function lastField(): HTMLElement | undefined {
  return field?.isConnected ? field : undefined;
}

function answersRequest(key: string): boolean {
  return /^[1-9]$/.test(key) && useSeen.getState().standing.requests.length > 0;
}

function giveBack(key: string): void {
  const isNowhere = document.activeElement === document.body && !answersRequest(key);

  if (isField(document.activeElement) || (!isNowhere && selectedText() === "")) {
    return;
  }

  if (field?.isConnected) {
    field.focus({ preventScroll: true });
  } else {
    focusField();
  }
}

export function followTyping(): () => void {
  const focused = ({ target }: FocusEvent): void => {
    if (target instanceof Element) {
      hold(target);
    }
  };

  const typed = (event: KeyboardEvent): void => {
    const { key, metaKey, ctrlKey } = event;
    const isPaste = (metaKey || ctrlKey) && key.toLowerCase() === "v";
    const isPress = key === " " && document.activeElement !== document.body;

    if (isPaste || ([...key].length === 1 && !metaKey && !ctrlKey && !isPress)) {
      giveBack(key);
    }
  };

  if (document.activeElement) {
    hold(document.activeElement);
  }

  document.addEventListener("focusin", focused);
  document.addEventListener("keydown", typed, true);

  return () => {
    document.removeEventListener("focusin", focused);
    document.removeEventListener("keydown", typed, true);
  };
}
