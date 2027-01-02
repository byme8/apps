import { useEffect, useMemo, useState } from "react";

import { useNamed } from "../marks/naming";
import { pressedText } from "./all";
import { entryAround } from "./ends";

type Ends = { from: number; to: number };

const NONE: readonly string[] = [];

function selectedEnds(): Ends | undefined {
  const selection = getSelection();
  const all = [selection?.anchorNode, selection?.focusNode, pressedText()];

  const [one, other = one] = all
    .map((node) => entryAround(node ?? null))
    .filter((entry) => entry !== undefined);

  if (one === undefined || other === undefined) {
    return undefined;
  }

  return { from: Math.min(one, other), to: Math.max(one, other) };
}

export function keysBetween(order: readonly number[], ends: Ends | undefined): readonly string[] {
  return ends ? order.filter((entry) => entry >= ends.from && entry <= ends.to).map(String) : NONE;
}

export function keysKept(
  order: readonly number[],
  ends: Ends | undefined,
  named: number | null,
): string[] {
  const keys = keysBetween(order, ends);
  const isMissing = named !== null && order.includes(named) && !keys.includes(String(named));

  return isMissing ? [...keys, String(named)] : [...keys];
}

export function useKeptKeys(order: readonly number[]): { keys: string[] } {
  const [ends, setEnds] = useState<Ends>();
  const named = useNamed(({ entry }) => entry);

  useEffect(() => {
    const look = (): void => {
      const now = selectedEnds();

      setEnds((last) => (last?.from === now?.from && last?.to === now?.to ? last : now));
    };

    document.addEventListener("selectionchange", look);
    document.addEventListener("pointerup", look);

    return () => {
      document.removeEventListener("selectionchange", look);
      document.removeEventListener("pointerup", look);
    };
  }, []);

  return useMemo(() => ({ keys: keysKept(order, ends, named) }), [ends, named, order]);
}
