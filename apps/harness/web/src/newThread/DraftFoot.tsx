import { useIsHero } from "./hero";

export function DraftFoot() {
  return useIsHero() && <div className="hidden min-h-0 flex-1 [@media(height>=544px)]:block" />;
}
