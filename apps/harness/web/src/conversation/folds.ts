import { useEffect } from "react";
import { create } from "zustand";

import { keyOf } from "../link/scope";
import { intend, useSeen } from "../link/store";
import type { Run, Scope, Shape } from "../link/types";
import { arrive, leave, stay } from "./following";
import { visit } from "./places";
import { placesOf } from "./runs";

export type Folds = {
  entries: ReadonlySet<string>;
  runs: ReadonlyMap<string, boolean>;
  inside: ReadonlySet<string>;
};

type Shown = { scope: Scope | null; order: readonly number[]; shape: Shape };

export const useFolds = create<Folds>()(() => ({
  entries: new Set(),
  runs: new Map(),
  inside: new Set(),
}));

export function isRunOpen(run: Run, { scope, order }: Shown, folds: Folds): boolean {
  if (!scope) {
    return false;
  }

  const chosen = folds.runs.get(keyOf(scope, run.first));

  if (chosen !== undefined || folds.entries.size === 0) {
    return chosen ?? false;
  }

  const inside = order.slice(order.indexOf(run.first), order.indexOf(run.last) + 1);

  return inside.some((entry) => folds.entries.has(keyOf(scope, entry)));
}

export function visible(shown: Shown, folds: Folds): readonly number[] {
  const { runs } = placesOf(shown.order, shown.shape);
  const closed = new Set(shown.shape.runs.filter((run) => !isRunOpen(run, shown, folds)));

  if (closed.size === 0) {
    return shown.order;
  }

  return shown.order.filter((entry) => {
    const run = runs.get(entry);

    return !run || entry === run.first || !closed.has(run);
  });
}

function chooseRun(scope: Scope, run: Run, isOpen: boolean): void {
  const runs = new Map(useFolds.getState().runs);

  runs.set(keyOf(scope, run.first), isOpen);
  useFolds.setState({ runs });
}

export function toggleRun(run: Run): void {
  const seen = useSeen.getState();

  if (seen.scope) {
    stay();
    chooseRun(seen.scope, run, !isRunOpen(run, seen, useFolds.getState()));
  }
}

export function toggle(entry: number): void {
  const seen = useSeen.getState();
  const { scope, order, shape } = seen;

  if (!scope) {
    return;
  }

  const place = keyOf(scope, entry);
  const entries = new Set(useFolds.getState().entries);
  const isOpen = !entries.delete(place);
  const run = placesOf(order, shape).runs.get(entry);

  if (isOpen) {
    entries.add(place);
  }

  stay();

  if (run) {
    chooseRun(scope, run, true);
  }

  useFolds.setState({ entries });
  intend({ kind: isOpen ? "unfold" : "fold", scope, entry });
}

export function useFold(entry: number): boolean {
  const place = useSeen(({ scope }) => (scope ? keyOf(scope, entry) : ""));

  return useFolds(({ entries }) => entries.has(place));
}

function placeInside(scope: Scope | null, entry: number, name: string): string {
  return scope ? `${keyOf(scope, entry)} ${name}` : "";
}

export function toggleInside(entry: number, name: string): void {
  const { scope } = useSeen.getState();
  const inside = new Set(useFolds.getState().inside);
  const place = placeInside(scope, entry, name);

  if (!inside.delete(place)) {
    inside.add(place);
  }

  stay();
  useFolds.setState({ inside });
}

export function useFoldInside(entry: number, name: string): boolean {
  const place = useSeen(({ scope }) => placeInside(scope, entry, name));

  return useFolds(({ inside }) => inside.has(place));
}

export function useIsRunOpen(run: Run | undefined): boolean {
  const folds = useFolds();

  return useSeen((seen) => run !== undefined && isRunOpen(run, seen, folds));
}

export function askForBodies(): void {
  const { scope, rows, bodies } = useSeen.getState();
  const { entries } = useFolds.getState();

  if (!scope || entries.size === 0) {
    return;
  }

  for (const entry of rows.keys()) {
    if (entries.has(keyOf(scope, entry)) && !bodies.has(entry)) {
      intend({ kind: "unfold", scope, entry });
    }
  }
}

export function useBodiesOfOpened(): void {
  useEffect(() => {
    return useSeen.subscribe((now, before) => {
      if (now.bodies !== before.bodies) {
        askForBodies();
      }
    });
  }, []);
}

function forget(scopes: string[]): void {
  const { entries, runs, inside } = useFolds.getState();
  const starts = scopes.map((scope) => scope.replace(/null\]$/, ""));
  const isKept = (place: string): boolean => !starts.some((start) => place.startsWith(start));

  useFolds.setState({
    entries: new Set([...entries].filter(isKept)),
    runs: new Map([...runs].filter(([place]) => isKept(place))),
    inside: new Set([...inside].filter(isKept)),
  });
}

function switched(now: Scope | null, before: Scope | null): void {
  if (before) {
    leave(before);
  }

  if (now) {
    const gone = visit(now);

    arrive(now);

    if (gone.length > 0) {
      forget(gone);
    }
  }
}

export function useSwitches(): void {
  useEffect(() => {
    switched(useSeen.getState().scope, null);

    return useSeen.subscribe(({ scope }, { scope: before }) => {
      if ((scope && keyOf(scope)) !== (before && keyOf(before))) {
        switched(scope, before);
      }
    });
  }, []);
}
