import { useSeen } from "../link/store";
import { type Shade, useDocumentIn, useShadeOf } from "../ui/shade";

export type { Shade };

export function useShade(): Shade {
  return useShadeOf(useSeen(({ appearance }) => appearance));
}

export function useShadeOfDocument(): void {
  useDocumentIn(useShade());
}
