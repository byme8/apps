import type { Query, SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../provider";
import { Summaries } from "./history/summary";
import type { LiveLimits } from "./live";
import { Title } from "./title";
import { Usage } from "./usage";

export class Aside {
  private readonly title: Title;
  private readonly usage: Usage;
  private readonly summaries: Summaries;

  constructor(
    session: () => string,
    private readonly sink: Sink,
    private readonly live: LiveLimits,
  ) {
    this.title = new Title(session, sink);
    this.usage = new Usage(sink);
    this.summaries = new Summaries(session, sink);
  }

  async opened(query: Query): Promise<void> {
    void this.usage.read(query);
    await this.title.read();
  }

  prompted(): void {
    this.title.readSoon();
  }

  noticed(message: SDKMessage, query: Query): void {
    if (message.type === "rate_limit_event") {
      this.live.tell(message.rate_limit_info, this.sink);
    }

    const isCompacted = message.type === "system" && message.subtype === "compact_boundary";

    if (isCompacted) {
      void this.summaries.read(message.uuid);
    }

    const isAnswer = message.type === "assistant" && !message.parent_tool_use_id;

    if (isAnswer) {
      this.usage.answered(message);
    }

    if (isCompacted || isAnswer) {
      void this.usage.read(query);
    }
  }

  turnEnded(query: Query): void {
    this.title.readSoon();
    void this.usage.read(query);
  }

  stop(): void {
    this.title.stop();
    this.usage.stop();
    this.summaries.stop();
  }
}
