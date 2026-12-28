import { create } from "zustand";

import { keyOf } from "../../link/scope";
import { useSeen } from "../../link/store";
import { stay } from "../following";

const useOpened = create<{ places: ReadonlySet<string> }>()(() => ({ places: new Set() }));

export function useNotesOpened(entry: number): { isOpen: boolean; toggle: () => void } {
  const place = useSeen(({ scope }) => (scope ? keyOf(scope, entry) : ""));
  const isOpen = useOpened(({ places }) => places.has(place));

  const toggle = (): void => {
    const places = new Set(useOpened.getState().places);

    if (!places.delete(place)) {
      places.add(place);
    }

    stay();
    useOpened.setState({ places });
  };

  return { isOpen, toggle };
}
