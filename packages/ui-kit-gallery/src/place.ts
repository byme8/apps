import { useSyncExternalStore } from "react";

function follow(changed: () => void): () => void {
  window.addEventListener("hashchange", changed);

  return () => window.removeEventListener("hashchange", changed);
}

export function usePlace(first: string): string {
  const hash = useSyncExternalStore(follow, () => window.location.hash);

  return hash.startsWith("#/") ? hash.slice(2) : first;
}
