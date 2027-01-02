import { focusOn, hasPopup } from "@nobs/ui-kit-web/place";

import { isUsageOpen } from "../../limits/open";
import { intend, isAsking, useSeen } from "../../link/store";
import { closeOver } from "../../shell/over";
import { focusMessage, isNowhere } from "../../shell/places";
import { followShift } from "./shift";

let from: Element | null = null;

export function isNewTaskOpen(): boolean {
  return useSeen.getState().newTask !== null;
}

function isInShellOrPage(): boolean {
  const focused = document.activeElement;

  return focused instanceof HTMLIFrameElement || focused?.closest("[data-shell]") != null;
}

function canOpen(): boolean {
  const { apparatus, scope } = useSeen.getState();
  const { isOn, main } = apparatus;
  const isElsewhere = isOn && main !== null && scope?.thread !== main;

  return isElsewhere && !isAsking() && !hasPopup() && !isUsageOpen();
}

function show(isShown: boolean): void {
  intend({ kind: "board", act: { kind: "newTask", isShown } });
}

export function openNewTask(): void {
  if (canOpen() && !isNewTaskOpen()) {
    from = document.activeElement;
    closeOver();
    show(true);
  }
}

export function openFork(thread: number): void {
  if (canOpen() && !isNewTaskOpen()) {
    from = document.querySelector(`[data-card="${thread}"] [data-opens]`);
    closeOver();
    intend({ kind: "board", act: { kind: "fork", thread } });
  }
}

export function closeNewTask(): void {
  if (isNewTaskOpen()) {
    show(false);
  }
}

export function giveFocusBack(): void {
  const last = from;

  from = null;

  if (!isNowhere()) {
    return;
  }

  const isThere = last instanceof HTMLElement && last !== document.body && last.checkVisibility();

  if (!isThere || !focusOn(last)) {
    focusMessage();
  }
}

function press(): void {
  if (isNewTaskOpen()) {
    if (!isAsking() && !hasPopup()) {
      closeNewTask();
    }
  } else if (!isInShellOrPage()) {
    openNewTask();
  }
}

export function followNewTask(): void {
  followShift(press);
}
