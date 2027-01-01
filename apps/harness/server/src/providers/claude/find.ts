import type { HarnessState } from "../../protocol";
import { readinessOf } from "../cli";

export const MIN_VERSION = "2.1.346";

export function readiness(): Promise<HarnessState> {
  return readinessOf({ program: "claude", minVersion: MIN_VERSION });
}
