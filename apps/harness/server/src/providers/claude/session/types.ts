import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Ask } from "../../../protocol";
import type { RunSettings } from "../../../workers/types";
import type { Sink } from "../../provider";
import type { LiveLimits } from "../live";

export type Start = {
  cli: string;
  folder: string;
  sink: Sink;
  ask: Ask;
  symbols: boolean;
  runs?: RunSettings | undefined;
  live: LiveLimits;
};

export type SystemMessage = Extract<SDKMessage, { type: "system" }>;
export type InitMessage = Extract<SystemMessage, { subtype: "init" }>;
export type Origin = { session: string; cutAt: string };
export type Summary = { id: string; text: string };

export type Resumed = {
  session: string;
  mark: string;
  read: string[];
  origin?: Origin;
  summaries?: Summary[];
};
