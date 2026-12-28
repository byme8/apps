import { useLayoutEffect, useRef } from "react";

import { giveFocusBack, takesFocus } from "./acts";

export function Screen({ thread }: { thread: number }) {
  const place = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const element = place.current;
    let isGone = false;
    let close = (): void => {};

    if (element) {
      void import("./xterm").then(({ openScreen }) => {
        if (!isGone) {
          const screen = openScreen(element, thread);

          close = screen.close;

          if (takesFocus(thread)) {
            screen.focus();
          }
        }
      });
    }

    return () => {
      const hadFocus = element?.contains(document.activeElement) ?? false;

      isGone = true;
      close();

      if (hadFocus) {
        giveFocusBack();
      }
    };
  }, [thread]);

  return (
    <div className="min-h-0 flex-1 pt-1.5 pl-2" data-shell>
      <div className="size-full overflow-hidden" ref={place} />
    </div>
  );
}
