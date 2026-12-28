import { type RefObject, useLayoutEffect, useRef } from "react";

import { useSeen } from "../../link/store";
import { currentOf, useCursor } from "../cursor";
import { heldRow, type Seen } from "./kept";
import { layoutOf } from "./layout";

type Tree = RefObject<HTMLDivElement | null>;
type Held = Seen & { order: readonly string[]; isSettled: boolean; isAtStart: boolean };
type Listed = Pick<ReturnType<typeof useSeen.getState>, "listOrder" | "listItems" | "finding">;

let isRowFollowed = false;

export function followRow(isFollowed: boolean): void {
  isRowFollowed = isFollowed;
}

function heldIn({ scrollTop }: HTMLElement, { listOrder, listItems, finding }: Listed): Held {
  const { order, tops, bottoms } = layoutOf(listOrder, listItems);

  return {
    order,
    offsets: tops.map((top) => top - scrollTop),
    top: bottoms.findIndex((bottom) => bottom > scrollTop),
    isSettled: finding.isSettled,
    isAtStart: scrollTop === 0,
  };
}

function putBack(tree: HTMLElement, before: Held): void {
  const { finding, listOrder, listItems } = useSeen.getState();

  if (before.isSettled !== finding.isSettled) {
    tree.scrollTop = 0;
  } else if (!before.isAtStart) {
    const held = heldRow(before.order, listOrder, before);
    const top = held && layoutOf(listOrder, listItems).tops[listOrder.indexOf(held.key)];

    if (held && top !== undefined) {
      tree.scrollTop = top - held.offset;
    }
  }
}

function showRow(tree: HTMLElement): void {
  const key = currentOf(useSeen.getState(), useCursor.getState().spot);

  const rows = [...tree.querySelectorAll<HTMLElement>("[data-row]")];

  rows.find(({ dataset }) => dataset.row === key)?.scrollIntoView({ block: "nearest" });
}

export function useAnchor(tree: Tree, look: () => void): void {
  const order = useSeen((seen) => seen.listOrder);
  const held = useRef<Held | null>(null);

  useLayoutEffect(
    () =>
      useSeen.subscribe((now, before) => {
        if (now.listOrder !== before.listOrder && tree.current) {
          held.current ??= heldIn(tree.current, before);
        }
      }),
    [tree],
  );

  useLayoutEffect(() => {
    if (tree.current && held.current) {
      putBack(tree.current, held.current);

      if (isRowFollowed || held.current.isSettled !== useSeen.getState().finding.isSettled) {
        isRowFollowed = false;
        showRow(tree.current);
      }

      look();
    }

    held.current = null;
  }, [tree, order, look]);
}
