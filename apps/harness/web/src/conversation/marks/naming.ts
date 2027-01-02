import { useEffect, useState } from "react";
import { create } from "zustand";

export const useNamed = create<{ entry: number | null }>()(() => ({ entry: null }));

export function useNamingOf(entry: number) {
  const [isNaming, setNaming] = useState(false);

  useEffect(() => {
    if (!isNaming) {
      return undefined;
    }

    useNamed.setState({ entry });

    return () => {
      useNamed.setState((held) => (held.entry === entry ? { entry: null } : held));
    };
  }, [entry, isNaming]);

  return [isNaming, setNaming] as const;
}
