import type { HarnessState } from "../../protocol";
import { readinessOf } from "../cli";

export const MIN_VERSION = "0.179.0";

export function readiness(): Promise<HarnessState> {
  return readinessOf({ program: "codex", minVersion: MIN_VERSION });
}
