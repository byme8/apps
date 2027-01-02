import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { hasPopup } from "@nobs/ui-kit-web/place";

import { follow, stay } from "../conversation/following";
import { useSeen } from "../link/store";
import { isPanelOpen } from "../panel/open";
import { backToThread } from "./showing";
import { type Way, wayOf } from "./way";

function scrollerIn(view: Element): Element | null {
  return view.querySelector('[data-testid="conversation"] > *');
}

function go(way: Way, scroller: Element | null): void {
  if (way === "back") {
    backToThread();
  } else if (way === "end") {
    follow();
  } else if (way === "start") {
    stay();
    scroller?.scrollTo({ top: 0 });
  } else {
    if (way.by < 0) {
      stay();
    }

    scroller?.scrollBy({ top: way.by });
  }
}

export function followKeysOf(view: HTMLElement): () => void {
  const press = (event: KeyboardEvent): void => {
    const { activeElement } = document;
    const isHere = activeElement === document.body || view.contains(activeElement);
    const { dialog, large, apparatus } = useSeen.getState();
    const isCovered = hasPopup() || dialog !== null || large !== null;
    const isTaken = event.defaultPrevented || isOfInputMethod(event) || isCovered;
    const scroller = scrollerIn(view);
    const way = wayOf(event, scroller?.clientHeight ?? 0);

    const isOfPanel = way === "back" && apparatus.isOn && isPanelOpen();

    if (way !== null && !isOfPanel && isHere && !isTaken) {
      event.preventDefault();
      go(way, scroller);
    }
  };

  document.addEventListener("keydown", press);

  return () => document.removeEventListener("keydown", press);
}
