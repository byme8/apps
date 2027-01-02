import { useEffect, useLayoutEffect, useRef } from "react";

import { intendInBox, useInNewTask, useIsUnder } from "../../link/box";
import { useSeen } from "../../link/store";
import type { Drag } from "../../link/types";
import { focusField } from "../../requests/focus";
import { toggle, useAsked } from "../../requests/view";

const CONVERSATION = '[data-testid="conversation"]';
const DROPPING = "data-dropping";

let taken = 0;

function paneOf(area: Element): Element | null {
  const newTask = area.closest("[data-new-task]");

  if (newTask) {
    return newTask;
  }

  const conversation = document.querySelector(CONVERSATION);
  let pane = area.parentElement?.parentElement ?? null;

  while (pane && conversation && !pane.contains(conversation)) {
    pane = pane.parentElement;
  }

  return pane;
}

function isOver(area: Element | null, { x, y }: Drag): area is Element {
  const under = document.elementFromPoint(x, y);

  return area !== null && under !== null && (paneOf(area)?.contains(under) ?? false);
}

function take({ number }: Drag, isAsked: boolean): void {
  taken = number;
  intendInBox((thread) => ({ kind: "compose", thread, act: { kind: "takeDrop", drag: number } }));

  if (isAsked) {
    toggle();
  }

  requestAnimationFrame(focusField);
}

function heedDrop(area: Element | null, drag: Drag, isAsked: boolean): void {
  if (!drag.isDropped || drag.number === taken) {
    return;
  }

  if (isOver(area, drag)) {
    take(drag, isAsked);
  } else {
    taken = drag.number;
  }
}

export function DropArea() {
  const area = useRef<HTMLSpanElement>(null);
  const isUnder = useIsUnder();
  const drag = useSeen((seen) => (isUnder ? null : seen.drag));
  const isInPane = !useInNewTask();
  const isAsked = useAsked() !== undefined && isInPane;

  useLayoutEffect(() => {
    const box = area.current?.previousElementSibling;

    if (drag && !drag.isDropped && isOver(area.current, drag)) {
      box?.setAttribute(DROPPING, "");
    }

    return () => box?.removeAttribute(DROPPING);
  }, [drag]);

  useEffect(() => {
    if (drag) {
      heedDrop(area.current, drag, isAsked);
    }
  }, [drag, isAsked]);

  return <span hidden ref={area} />;
}
