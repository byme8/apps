import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { hasPopup } from "@nobs/ui-kit-web/place";

import { isUsageOpen } from "../../limits/open";
import { intend, useSeen } from "../../link/store";
import { useOver } from "../../shell/over";
import { focusMessage, isInSidebar } from "../../shell/places";
import { isDragging } from "../drag/PressSensor";
import { clearSearch, useSearch } from "./typed";

export const SEARCH_FIELD = "thread-search";

function wentBack(): boolean {
  if (useSearch.getState().text !== "") {
    clearSearch();
  } else if (useSeen.getState().finding.isSettled) {
    intend({ kind: "showSettled", isShown: false });
  } else if (document.activeElement?.id === SEARCH_FIELD && !useOver.getState().isOver) {
    focusMessage();
  } else {
    return false;
  }

  return true;
}

function press(event: KeyboardEvent): void {
  const { key, altKey, ctrlKey, metaKey, shiftKey } = event;
  const isAlone = !altKey && !ctrlKey && !metaKey && !shiftKey;
  const isPlain = key === "Escape" && isAlone && !isOfInputMethod(event);
  const isCovered = useSeen.getState().dialog !== null || isUsageOpen();
  const isAtOther = isCovered || hasPopup() || isDragging();

  const { isOver } = useOver.getState();

  if (isPlain && !isAtOther && isInSidebar() && wentBack()) {
    event.preventDefault();

    if (isOver) {
      event.stopImmediatePropagation();
    }
  }
}

export function followEscape(): void {
  window.addEventListener("keydown", press, true);
}
