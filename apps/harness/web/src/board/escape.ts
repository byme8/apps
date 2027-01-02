import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { hasPopup } from "@nobs/ui-kit-web/place";

import { hide, useCiting } from "../cite/selection";
import { focusEdit, restoreEdit } from "../composer/queue/edited";
import { isUsageOpen } from "../limits/open";
import { intend, useSeen } from "../link/store";
import { close as closePanel, isPanelOpen } from "../panel/open";
import { focusField } from "../requests/focus";
import { isAnyOver } from "../shell/over";
import { focusMessage } from "../shell/places";
import { backToThread } from "../sub-agent/showing";
import { showBoard } from "./acts";
import { closeNewTask, isNewTaskOpen } from "./newTask/opening";

let isForOthers = false;

function isTakenByOthers(): boolean {
  if (isNewTaskOpen()) {
    return hasPopup() || useSeen.getState().dialog !== null;
  }

  const { released, opened } = useCiting.getState();
  const isOver = isUsageOpen() || isAnyOver() || hasPopup();

  return isOver || useSeen.getState().dialog !== null || released !== null || opened !== null;
}

function stepBack(isFromPage: boolean): void {
  const { scope, large, messageBox } = useSeen.getState();
  const editing = messageBox?.queue.editing;

  if (isNewTaskOpen()) {
    closeNewTask();

    return;
  }

  if (!scope) {
    return;
  }

  if (large) {
    intend({ kind: "closeLarge", number: large.number });
  } else if (isPanelOpen()) {
    closePanel();
    focusMessage();
  } else if (scope.subAgent !== null) {
    backToThread();
  } else if (editing && isFromPage) {
    focusEdit();
  } else if (editing) {
    restoreEdit({ thread: scope.thread, key: editing.key });
    focusField();
  } else {
    showBoard();
  }
}

export function leavePage(): void {
  if (!useSeen.getState().apparatus.isOn) {
    focusMessage();
  } else if (useCiting.getState().released) {
    hide();
    focusMessage();
  } else {
    stepBack(true);
  }
}

function press(event: KeyboardEvent): void {
  const { key, repeat, target, altKey, ctrlKey, metaKey, shiftKey, defaultPrevented } = event;
  const isPlain = key === "Escape" && !(repeat || altKey || ctrlKey || metaKey || shiftKey);
  const isInShell = target instanceof Element && target.closest("[data-shell]") !== null;
  const isTaken = defaultPrevented || isForOthers || isInShell || isOfInputMethod(event);

  if (isPlain && !isTaken && useSeen.getState().apparatus.isOn) {
    event.preventDefault();
    stepBack(false);
  }
}

export function followEscape(): void {
  window.addEventListener("keydown", () => (isForOthers = isTakenByOthers()), true);
  window.addEventListener("keydown", press);
}
