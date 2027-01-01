import type {
  Query,
  SDKAssistantMessage,
  SDKControlGetContextUsageResponse,
} from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../log";
import type { ContextUsage } from "../../protocol";
import type { Sink } from "../provider";

const LONG_CACHE_SECONDS = 60 * 60;
const SHORT_CACHE_SECONDS = 5 * 60;

type Told = Pick<
  SDKControlGetContextUsageResponse,
  "totalTokens" | "rawMaxTokens" | "autoCompactThreshold" | "isAutoCompactEnabled"
>;

function usageOf(told: Told): ContextUsage {
  const { totalTokens: used, rawMaxTokens: size, autoCompactThreshold: at } = told;
  const compacts = told.isAutoCompactEnabled && at !== undefined && at > 0 && at <= size;

  return { used, size, ...(compacts ? { compactsAt: at } : {}) };
}

function cacheSecondsOf({ message }: SDKAssistantMessage): number | undefined {
  const written = message.usage?.cache_creation;

  if (written?.ephemeral_1h_input_tokens) {
    return LONG_CACHE_SECONDS;
  }

  return written?.ephemeral_5m_input_tokens ? SHORT_CACHE_SECONDS : undefined;
}

export class Usage {
  private cacheSeconds: number | undefined;
  private isStopped = false;
  private isReading = false;
  private isOutdated = false;

  constructor(private readonly sink: Sink) {}

  answered(message: SDKAssistantMessage): void {
    this.cacheSeconds = cacheSecondsOf(message) ?? this.cacheSeconds;
  }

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
        const { cacheSeconds } = this;
        const cache = cacheSeconds === undefined ? {} : { cacheSeconds };

        this.sink({ event: "usage", data: { ...usageOf(told), ...cache } });
      }
    } catch (error) {
      if (!this.isStopped) {
        logError("the context usage", error);
      }
    }
  }
}
