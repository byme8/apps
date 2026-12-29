import { type RefObject, useEffect, useEffectEvent } from "react";

import { isOfInputMethod } from "../../ui/inputMethod";
import { hasPopup } from "../../ui/place";

export function useEscape(root: RefObject<HTMLElement | null>, onClose: () => void): void {
  const close = useEffectEvent(onClose);

  useEffect(() => {
    const press = (event: KeyboardEvent): void => {
      const { target, key } = event;
      const isInside = target instanceof Node && root.current?.contains(target);
      const isMeant = isInside || target === document.body;
      const isTaken = event.defaultPrevented || isOfInputMethod(event) || hasPopup();

      if (isMeant && key === "Escape" && !isTaken) {
        close();
      }
    };

    document.addEventListener("keydown", press);

    return () => document.removeEventListener("keydown", press);
  }, [root]);
}
