import { create } from "zustand";

import { keyOf } from "../../link/scope";
import { useSeen } from "../../link/store";
import { stay } from "../following";

const useOpen = create<{ entries: ReadonlySet<string> }>()(() => ({ entries: new Set() }));

export function useIsOpen(entry: number): boolean {
  const place = useSeen(({ scope }) => (scope ? keyOf(scope, entry) : ""));

  return useOpen(({ entries }) => entries.has(place));
}

export function toggle(entry: number): void {
  const { scope } = useSeen.getState();
  const entries = new Set(useOpen.getState().entries);
  const place = scope ? keyOf(scope, entry) : "";

  if (!entries.delete(place)) {
    entries.add(place);
  }

  stay();
  useOpen.setState({ entries });
}
