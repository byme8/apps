import { type RefObject, useLayoutEffect, useRef } from "react";

import { useSeen } from "../../link/store";
import { currentOf, useCursor } from "../cursor";
import { heldRow, type Seen } from "./kept";

type Tree = RefObject<HTMLDivElement | null>;
type Laid = Seen & { order: readonly string[]; isSettled: boolean; isAtStart: boolean };

let isRowFollowed = false;

export function followRow(isFollowed: boolean): void {
  isRowFollowed = isFollowed;
}

function rowsOf(tree: HTMLElement): HTMLElement[] {
  return [...tree.querySelectorAll<HTMLElement>("[data-row]")];
}

function offsetIn(tree: HTMLElement, row: HTMLElement): number {
  return row.getBoundingClientRect().top - tree.getBoundingClientRect().top - tree.clientTop;
}

function layOf(tree: HTMLElement, isSettled: boolean): Laid {
  const rows = rowsOf(tree);
  const start = tree.getBoundingClientRect().top + tree.clientTop;
  const places = rows.map((row) => row.getBoundingClientRect());

  return {
    order: rows.map(({ dataset }) => dataset.row ?? ""),
    offsets: places.map(({ top }) => top - start),
    top: places.findIndex(({ bottom }) => bottom > start),
    isSettled,
    isAtStart: tree.scrollTop === 0,
  };
}

function putBack(tree: HTMLElement, laid: Laid): void {
  const seen = useSeen.getState();

  if (laid.isSettled !== seen.finding.isSettled) {
    tree.scrollTop = 0;
  } else if (!laid.isAtStart) {
    const held = heldRow(laid.order, seen.listOrder, laid);
    const row = rowsOf(tree).find(({ dataset }) => dataset.row === held?.key);

    if (held && row) {
      tree.scrollTop += offsetIn(tree, row) - held.offset;
    }
  }
}

function showRow(tree: HTMLElement): void {
  const key = currentOf(useSeen.getState(), useCursor.getState().spot);

  rowsOf(tree)
    .find(({ dataset }) => dataset.row === key)
    ?.scrollIntoView({ block: "nearest" });
}

export function useAnchor(tree: Tree, order: readonly string[]): void {
  const laid = useRef<Laid | null>(null);

  useLayoutEffect(
    () =>
      useSeen.subscribe((now, before) => {
        if (now.listOrder !== before.listOrder && tree.current) {
          laid.current ??= layOf(tree.current, before.finding.isSettled);
        }
      }),
    [tree],
  );

  useLayoutEffect(() => {
    if (tree.current && laid.current) {
      putBack(tree.current, laid.current);

      if (isRowFollowed || laid.current.isSettled !== useSeen.getState().finding.isSettled) {
        isRowFollowed = false;
        showRow(tree.current);
      }
    }

    laid.current = null;
  }, [tree, order]);
}
