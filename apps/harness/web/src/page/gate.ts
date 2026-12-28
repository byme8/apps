import { hasEntered } from "./focus";

let isStuck = false;

export function spendAction(): void {
  if (navigator.userActivation.isActive) {
    try {
      document.createElement("input").showPicker();
    } catch (error) {
      console.warn("an action of the user could not be used up", error);
    }
  }

  isStuck = navigator.userActivation.isActive;
}

function isFresh(): boolean {
  const { isActive } = navigator.userActivation;

  isStuck &&= isActive;

  return isActive && !isStuck;
}

export function takeAction(frame: HTMLIFrameElement): boolean {
  if (!hasEntered(frame) || !isFresh()) {
    return false;
  }

  spendAction();

  return true;
}
