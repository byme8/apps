import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Ask } from "../../../protocol";
import type { Sink } from "../../provider";

export type Start = { cli: string; folder: string; sink: Sink; ask: Ask };
export type SystemMessage = Extract<SDKMessage, { type: "system" }>;
export type InitMessage = Extract<SystemMessage, { subtype: "init" }>;
export type Resumed = { session: string; mark: string; read: string[] };
