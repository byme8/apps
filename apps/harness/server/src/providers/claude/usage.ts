import type { Query, SDKControlGetContextUsageResponse } from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../log";
import type { Sink } from "../provider";

type Told = Pick<
  SDKControlGetContextUsageResponse,
  "totalTokens" | "rawMaxTokens" | "autoCompactThreshold" | "isAutoCompactEnabled"
>;

function usageOf(told: Told): { used: number; size: number; compactsAt?: number } {
  const { totalTokens: used, rawMaxTokens: size, autoCompactThreshold: at } = told;
  const compacts = told.isAutoCompactEnabled && at !== undefined && at > 0 && at <= size;

  return { used, size, ...(compacts ? { compactsAt: at } : {}) };
}

export class Usage {
  private isStopped = false;
  private isReading = false;
  private isOutdated = false;

  constructor(private readonly sink: Sink) {}

  async read(query: Query): Promise<void> {
    this.isOutdated = true;

    if (this.isReading) {
      return;
    }

    this.isReading = true;

    while (this.isOutdated && !this.isStopped) {
      this.isOutdated = false;
      await this.tell(query);
    }

    this.isReading = false;
  }

  stop(): void {
    this.isStopped = true;
  }

  private async tell(query: Query): Promise<void> {
    try {
      const told = await query.getContextUsage({ detail: "summary" });

      if (!this.isStopped && told.rawMaxTokens > 0) {
        this.sink({ event: "usage", data: usageOf(told) });
      }
    } catch (error) {
      if (!this.isStopped) {
        logError("the context usage", error);
      }
    }
  }
}
