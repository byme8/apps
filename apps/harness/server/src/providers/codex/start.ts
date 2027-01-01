import type { RunSettings } from "../../workers/types";
import type { Host } from "../provider";
import type { CodexLimits } from "./limits";

export type Start = Host & { cli: string; limits: CodexLimits; runs: RunSettings | undefined };
