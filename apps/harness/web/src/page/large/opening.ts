import { focusOn } from "@nobs/ui-kit-web/place";
import { type RefObject, useLayoutEffect } from "react";

import { isTypedIn } from "../../requests/focus";
import { focusMessage } from "../../shell/places";

function isLost(): boolean {
  return document.activeElement === null || document.activeElement === document.body;
}

export function useWayBack(root: RefObject<HTMLElement | null>): void {
  useLayoutEffect(() => {
    const view = root.current;
    const from = document.activeElement;
    const opener = from instanceof HTMLElement && from !== document.body ? from : null;

    if (!isTypedIn(from)) {
      focusOn(view?.querySelector<HTMLElement>("[data-back]"));
    }

    return () => {
      const isInside = view?.contains(document.activeElement) ?? false;

      setTimeout(() => {
        if ((isInside || isLost()) && !focusOn(opener?.isConnected ? opener : null)) {
          focusMessage();
        }
      });
    };
  }, [root]);
}
