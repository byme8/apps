import type { Query } from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../log";
import type { Sink } from "../provider";

export class Usage {
  private isStopped = false;

  constructor(private readonly sink: Sink) {}

  async read(query: Query): Promise<void> {
    try {
      const { totalTokens, rawMaxTokens } = await query.getContextUsage({ detail: "summary" });

      if (!this.isStopped && rawMaxTokens > 0) {
        this.sink({ event: "usage", data: { used: totalTokens, size: rawMaxTokens } });
      }
    } catch (error) {
      if (!this.isStopped) {
        logError("the context usage", error);
      }
    }
  }

  stop(): void {
    this.isStopped = true;
  }
}
