import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";

import { useSeen } from "../link/store";
import { actOf } from "../shell/keys";
import { closeUsage, focusUsage, isInUsage } from "./open";

const PASSING = ["usage", "settings", "quit", "reload"];
const INSIDE = ["Tab", "Enter", " ", "PageUp", "PageDown", "Home", "End"];

function passes(event: KeyboardEvent): boolean {
  const { key, target, altKey, ctrlKey, metaKey } = event;

  if (altKey || ctrlKey || metaKey) {
    return PASSING.includes(actOf(event) ?? "");
  }

  return isInUsage(target) && (INSIDE.includes(key) || key.startsWith("Arrow"));
}

function takesAll({ key, code, altKey, ctrlKey, metaKey }: KeyboardEvent): boolean {
  return !altKey && (ctrlKey || metaKey) && (key.toLowerCase() === "a" || code === "KeyA");
}

function typesBehind({ target, altKey, ctrlKey, metaKey }: KeyboardEvent): boolean {
  return !altKey && !ctrlKey && !metaKey && !isInUsage(target);
}

function press(event: KeyboardEvent): void {
  if (useSeen.getState().dialog || passes(event)) {
    return;
  }

  event.stopPropagation();

  if (event.key === "Escape" && !isOfInputMethod(event)) {
    event.preventDefault();
    closeUsage();
  } else if (event.key === "Tab" && !isInUsage(event.target)) {
    event.preventDefault();
    focusUsage();
  } else if (actOf(event) !== null || takesAll(event) || typesBehind(event)) {
    event.preventDefault();
  }
}

export function guardKeys(): () => void {
  window.addEventListener("keydown", press, true);

  return () => window.removeEventListener("keydown", press, true);
}
