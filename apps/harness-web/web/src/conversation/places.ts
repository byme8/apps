import type { LegendListRef } from "@legendapp/list/react";

import { keyOf } from "../link/scope";
import type { Scope } from "../link/types";

type Place = { entry: number; offset: number };
type Viewed = { index: number; viewOffset: number };
type Start = { initialScrollAtEnd: true } | { initialScrollIndex: Viewed };

export const KEPT = 10;

const places = new Map<string, Place | null>();

export function visit(scope: Scope): string[] {
  const key = keyOf(scope);
  const place = places.get(key) ?? null;

  places.delete(key);
  places.set(key, place);

  const gone = [...places.keys()].slice(0, -KEPT);

  gone.forEach((old) => places.delete(old));

  return gone;
}

export function keepPlace(scope: Scope, list: LegendListRef | null, isPaused: boolean): void {
  const first = list?.anchorVisibleContent({ hold: false });

  if (list && first) {
    const isAtEnd = !isPaused && list.getState().isAtEnd;

    places.set(keyOf(scope), isAtEnd ? null : { entry: Number(first.key), offset: first.offset });
  }
}

export function hasPlace(scope: Scope): boolean {
  return places.get(keyOf(scope)) != null;
}

export function startOf(scope: Scope | null, shown: readonly number[]): Start {
  const place = scope && places.get(keyOf(scope));
  const index = place ? shown.findLastIndex((entry) => entry <= place.entry) : -1;

  if (!place || index < 0) {
    return { initialScrollAtEnd: true };
  }

  return { initialScrollIndex: { index, viewOffset: -place.offset } };
}
