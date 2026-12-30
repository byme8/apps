import { focusOn } from "@nobs/ui-kit-web/place";
import { type RefObject, useLayoutEffect, useRef } from "react";

import { focusMessage } from "../shell/places";
import { wasOpenedByUser } from "./open";

type Place = RefObject<HTMLElement | null>;

function isLost(): boolean {
  return document.activeElement === null || document.activeElement === document.body;
}

function useOpener(root: Place, content: Place, thread: number): void {
  useLayoutEffect(() => {
    const view = root.current;
    let opener = document.activeElement;

    const enter = ({ relatedTarget }: FocusEvent): void => {
      if (relatedTarget instanceof HTMLElement && !view?.contains(relatedTarget)) {
        opener = relatedTarget;
      }
    };

    view?.addEventListener("focusin", enter);

    if (wasOpenedByUser(thread)) {
      focusOn(content.current);
    }

    return () => {
      const isInside = view?.contains(document.activeElement) ?? false;

      view?.removeEventListener("focusin", enter);

      setTimeout(() => {
        const isThere = opener instanceof HTMLElement && opener !== document.body;
        const before = isThere && opener?.isConnected ? (opener as HTMLElement) : null;

        if ((isInside || isLost()) && !focusOn(before)) {
          focusMessage();
        }
      });
    };
  }, [content, root, thread]);
}

function useFocusOnStep(root: Place, content: Place, step: number): void {
  const last = useRef(step);
  const hadFocus = useRef(false);

  useLayoutEffect(() => {
    const view = root.current;

    const enter = (): void => {
      hadFocus.current = true;
    };

    const leave = ({ relatedTarget }: FocusEvent): void => {
      hadFocus.current = relatedTarget instanceof Node && (view?.contains(relatedTarget) ?? false);
    };

    view?.addEventListener("focusin", enter);
    view?.addEventListener("focusout", leave);

    return () => {
      view?.removeEventListener("focusin", enter);
      view?.removeEventListener("focusout", leave);
    };
  }, [root]);

  useLayoutEffect(() => {
    const isInside = root.current?.contains(document.activeElement) ?? false;

    if (last.current !== step && (isInside || (hadFocus.current && isLost()))) {
      focusOn(content.current);
    }

    last.current = step;
  }, [content, root, step]);
}

export function usePanelFocus(root: Place, content: Place, at: { thread: number; step: number }) {
  useFocusOnStep(root, content, at.step);
  useOpener(root, content, at.thread);
}
