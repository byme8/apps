import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../../provider";

export type Start = { cli: string; folder: string; sink: Sink };
export type SystemMessage = Extract<SDKMessage, { type: "system" }>;
export type InitMessage = Extract<SystemMessage, { subtype: "init" }>;
export type Resumed = { session: string; mark: string; read: string[] };
