import type { AnchoredEndSpaceConfig } from "@legendapp/list/react";
import { useState } from "react";

import { keyOf } from "../link/scope";
import { useSeen } from "../link/store";
import type { Scope } from "../link/types";
import { FIRST, TURN } from "./spacing";

const MOST_OF_MESSAGE = 240;

const atFirstVisit = new Map<string, number | undefined>();

function lastOfUser(): number | undefined {
  const { order, rows } = useSeen.getState();

  return order.findLast((entry) => {
    const row = rows.get(entry);

    return row?.kind === "text" && row.voice === "user";
  });
}

function firstSeen(scope: Scope | null): number | undefined {
  const key = scope ? keyOf(scope) : "";

  if (!atFirstVisit.has(key)) {
    const { inTurn } = useSeen.getState().standing;

    atFirstVisit.set(key, inTurn ? undefined : lastOfUser());
  }

  return atFirstVisit.get(key);
}

export function useAnchor(
  scope: Scope | null,
  shown: readonly number[],
): { anchoredEndSpace?: AnchoredEndSpaceConfig } {
  const [before] = useState(() => firstSeen(scope));
  const last = useSeen(lastOfUser);

  if (scope?.subAgent !== null || last === undefined || last === before) {
    return {};
  }

  const anchorIndex = shown.lastIndexOf(last);
  const anchorOffset = anchorIndex === 0 ? 0 : FIRST - TURN;

  if (anchorIndex < 0) {
    return {};
  }

  return { anchoredEndSpace: { anchorIndex, anchorOffset, anchorMaxSize: MOST_OF_MESSAGE } };
}
