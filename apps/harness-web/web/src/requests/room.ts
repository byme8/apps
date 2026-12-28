import { type RefObject, useLayoutEffect } from "react";

import { useView } from "./view";

export function useRoom(root: RefObject<HTMLElement | null>): void {
  useLayoutEffect(() => {
    const pane = root.current?.parentElement;

    if (!pane) {
      return undefined;
    }

    const measure = (): void => {
      const above = pane.querySelector("header")?.offsetHeight ?? 0;

      useView.setState({ room: pane.clientHeight - above });
    };

    const watch = new ResizeObserver(measure);

    measure();
    watch.observe(pane);

    return () => {
      watch.disconnect();
    };
  }, [root]);
}
