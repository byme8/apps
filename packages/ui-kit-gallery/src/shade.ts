import type { Shade } from "@nobs/ui-kit-web/shade";
import { createContext, useContext } from "react";

export const ShadeContext = createContext<Shade>("light");

export function useShade(): Shade {
  return useContext(ShadeContext);
}
