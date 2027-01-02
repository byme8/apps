import { create } from "zustand";

import { applied, hasGap, NOTHING, type Seen } from "./apply";
import { carrier } from "./carrier";
import type { Batch, Body, Intent, ListItem, Request, Row, Scope, Typed } from "./types";

type Before = (intent: Intent) => void;
type Unsent = () => Typed | null;

const before = new Set<Before>();
let takeUnsent: Unsent = () => null;

export const useSeen = create<Seen>()(() => NOTHING);

export function isAsking(): boolean {
  const { dialog, device } = useSeen.getState();

  return dialog !== null || device !== null;
}

export function useRow(key: number): Row | undefined {
  return useSeen(({ rows }) => rows.get(key));
}

export function useBody(key: number): Body | undefined {
  return useSeen(({ bodies }) => bodies.get(key));
}

export function useRequests(): Request[] {
  return useSeen(({ standing }) => standing.requests);
}

export function useScope(): Scope | null {
  return useSeen(({ scope }) => scope);
}

export function useListItem(key: string): ListItem | undefined {
  return useSeen(({ listItems }) => listItems.get(key));
}

export function useTitle(thread: number): string | undefined {
  return useSeen(({ titles }) => titles.get(thread));
}

export function beforeIntent(run: Before): () => void {
  before.add(run);

  return () => {
    before.delete(run);
  };
}

export function answerFlush(take: Unsent): void {
  takeUnsent = take;
}

export function intend(intent: Intent): void {
  for (const run of before) {
    run(intent);
  }

  carrier.intend(intent);
}

export function intendHere(make: (thread: number) => Intent): void {
  const { scope } = useSeen.getState();

  if (scope) {
    intend(make(scope.thread));
  }
}

function hear(batch: Batch): void {
  const seen = useSeen.getState();

  if (hasGap(seen, batch)) {
    if (!seen.isWaiting) {
      useSeen.setState({ isWaiting: true });
      intend({ kind: "again" });
    }

    return;
  }

  useSeen.setState(applied(seen, batch));

  for (const change of batch.changes) {
    if (change.kind === "flush") {
      intend({ kind: "flushed", number: change.number, typed: takeUnsent() });
    }
  }
}

export function follow(): void {
  carrier.subscribe(hear);
}
