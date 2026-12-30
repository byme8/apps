import { focusOn } from "@nobs/ui-kit-web/place";
import { type FocusEvent, type RefObject, useEffect, useRef } from "react";

import { useSeen } from "../link/store";
import { focusList, focusMessage } from "../shell/places";
import { setSpot, useCursor } from "./cursor";
import { useAnchor } from "./tree/anchor";
import { useView } from "./tree/view";

type Tree = RefObject<HTMLDivElement | null>;

export function rowOf(tree: HTMLElement | null, key: string | null): HTMLElement | null {
  const rows = [...(tree?.querySelectorAll<HTMLElement>("[data-row]") ?? [])];

  return rows.find(({ dataset }) => dataset.row === key) ?? null;
}

function useFocusOf(tree: Tree, isInside: RefObject<boolean>, current: string | null): void {
  const order = useSeen((seen) => seen.listOrder);

  useEffect(() => {
    const row = rowOf(tree.current, current);
    const { isQuiet } = useCursor.getState();

    if (isInside.current && row && row !== document.activeElement) {
      focusOn(row);
    }

    if (!isQuiet) {
      row?.scrollIntoView({ block: "nearest" });
    }
  }, [tree, isInside, current]);

  useEffect(() => {
    if (isInside.current && document.activeElement === document.body) {
      focusOn(rowOf(tree.current, current));
    }
  }, [tree, isInside, current, order]);

  useEffect(
    () => () => {
      const { dialog, finding } = useSeen.getState();

      if (isInside.current && !dialog) {
        setTimeout(finding.isSettled ? focusList : focusMessage);
      }
    },
    [isInside],
  );
}

export function useFollowing(current: string | null) {
  const tree = useRef<HTMLDivElement>(null);
  const isInside = useRef(false);

  const { view, look } = useView(tree);

  useAnchor(tree, look);

  useFocusOf(tree, isInside, current);

  const inside = {
    onBlur: ({ target, relatedTarget }: FocusEvent): void => {
      if (relatedTarget || target.isConnected) {
        isInside.current = tree.current?.contains(relatedTarget) ?? false;
      }
    },
    onFocus: ({ target }: FocusEvent<HTMLElement>): void => {
      isInside.current = true;
      setSpot(target.dataset.row ?? current);
    },
  };

  return { tree, inside, view, look };
}
