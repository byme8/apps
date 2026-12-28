import { useEffect, useSyncExternalStore } from "react";

import type { Appearance } from "../link/types";

export type Shade = "light" | "dark";

const system = window.matchMedia("(prefers-color-scheme: dark)");

function followSystem(changed: () => void): () => void {
  system.addEventListener("change", changed);

  return () => {
    system.removeEventListener("change", changed);
  };
}

export function useShadeOf(chosen: Appearance): Shade {
  const isDark = useSyncExternalStore(followSystem, () => system.matches);
  const ofSystem = isDark ? "dark" : "light";

  return chosen === "system" ? ofSystem : chosen;
}

export function useDocumentIn(shade: Shade): void {
  useEffect(() => {
    document.documentElement.classList.toggle("dark", shade === "dark");
  }, [shade]);
}
