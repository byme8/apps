import { type Shade, useDocumentIn, useShadeOf } from "@nobs/ui-kit-web/shade";

import { useSeen } from "../link/store";

export type { Shade };

export function useShade(): Shade {
  return useShadeOf(useSeen(({ appearance }) => appearance));
}

export function useShadeOfDocument(): void {
  useDocumentIn(useShade());
}
