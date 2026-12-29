import type { Options } from "@anthropic-ai/claude-agent-sdk";

import type { Resumed } from "./types";

export type Beginning = Pick<Options, "sessionId" | "resume" | "forkSession" | "resumeSessionAt">;

export function beginning(id: string, resumed: Resumed | undefined): Beginning {
  if (!resumed) {
    return { sessionId: id };
  }

  if (!resumed.origin) {
    return { resume: id };
  }

  const { session, cutAt } = resumed.origin;

  return { resume: session, forkSession: true, sessionId: id, resumeSessionAt: cutAt };
}
