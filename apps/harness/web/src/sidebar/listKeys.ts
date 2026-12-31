import { isMenuKey } from "@nobs/ui-kit-web/place";
import { isMac } from "@nobs/ui-kit-web/platform";
import type { KeyboardEvent } from "react";

import { intend, useSeen } from "../link/store";
import type { ListItem } from "../link/types";
import { fold, type Opening, openThread, remove, toggle, turnAside } from "./acts";
import { openRun } from "./runs/open";
import { currentOf, parentOf, setSpot, stepped, useCursor } from "./cursor";

type Row = { key: string; item: ListItem; order: readonly string[] };

function press({ key, item }: Row, by: Opening): void {
  if (item.kind === "thread") {
    openThread(item, by);
  } else if (item.kind === "run") {
    openRun(item, false);
  } else {
    toggle(key);
  }
}

function expand({ key, item, order }: Row): void {
  if (item.kind === "run") {
    return;
  }

  if (item.kind === "thread") {
    const { below, isFolded, isSettled } = item.placed;

    if (isFolded) {
      fold(item.id, false);
    } else if (below > 0 && !isSettled) {
      setSpot(stepped(order, key, 1));
    }
  } else if (item.isCollapsed) {
    toggle(key);
  } else {
    setSpot(stepped(order, key, 1));
  }
}

function collapse({ key, item, order }: Row): void {
  if (item.kind === "run") {
    setSpot(parentOf(order, useSeen.getState().listItems, key) ?? key);

    return;
  }

  if (item.kind !== "thread") {
    if (!item.isCollapsed) {
      toggle(key);
    }

    return;
  }

  const { below, isFolded, isSettled } = item.placed;

  if (!isSettled && below > 0 && !isFolded) {
    fold(item.id, true);
  } else if (!isSettled) {
    setSpot(parentOf(order, useSeen.getState().listItems, key) ?? key);
  }
}

function removeRow({ item }: Row): void {
  if (item.kind === "thread") {
    remove(item.id);
  }
}

function rename({ item }: Row): void {
  if (item.kind === "thread") {
    intend({ kind: "rename", thread: item.id });
  } else if (item.kind === "group") {
    intend({ kind: "renameGroup", group: item.group });
  }
}

const PLAIN: Record<string, (row: Row) => void> = {
  ArrowUp: ({ key, order }) => setSpot(stepped(order, key, -1)),
  ArrowDown: ({ key, order }) => setSpot(stepped(order, key, 1)),
  Home: ({ order }) => setSpot(order[0] ?? null),
  End: ({ order }) => setSpot(order.at(-1) ?? null),
  ArrowRight: expand,
  ArrowLeft: collapse,
  " ": (row) => press(row, "look"),
  Enter: (row) => press(row, "enter"),
  Delete: removeRow,
  F2: rename,
};

function actOf(event: KeyboardEvent): ((row: Row) => void) | undefined {
  const { key, altKey, ctrlKey, metaKey, shiftKey } = event;

  if (isMac && metaKey && !altKey && !ctrlKey && !shiftKey && key === "Backspace") {
    return removeRow;
  }

  return altKey || ctrlKey || metaKey || shiftKey ? undefined : PLAIN[key];
}

export function settleCurrent(): void {
  const seen = useSeen.getState();
  const key = currentOf(seen, useCursor.getState().spot);
  const item = key === null ? undefined : seen.listItems.get(key);
  const isInList = document.activeElement?.closest('[role="tree"]');

  if (isInList && item?.kind === "thread") {
    turnAside(item);
  }
}

export function pressInList(event: KeyboardEvent, openMenu: (key: string) => void): void {
  const seen = useSeen.getState();
  const key = currentOf(seen, useCursor.getState().spot);
  const item = key === null ? undefined : seen.listItems.get(key);
  const act = actOf(event);

  if (key === null || !item || (!act && !isMenuKey(event))) {
    return;
  }

  event.preventDefault();

  if (act) {
    act({ key, item, order: seen.listOrder });
  } else {
    openMenu(key);
  }
}
