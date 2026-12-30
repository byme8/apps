import { useLayoutEffect, useSyncExternalStore } from "react";

export type Appearance = "system" | "light" | "dark";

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
  useLayoutEffect(() => {
    document.documentElement.classList.toggle("dark", shade === "dark");
  }, [shade]);
}
