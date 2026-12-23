import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../../provider";

export class Mark {
  private candidate: string | undefined;
  private sent: string | undefined;

  constructor(
    resumed: string | undefined,
    private readonly sink: Sink,
  ) {
    this.candidate = resumed;
    this.sent = resumed;
  }

  get current(): string | undefined {
    return this.sent;
  }

  begin(uuid: string): void {
    this.candidate = uuid;
  }

  forget(): void {
    this.candidate = undefined;
    this.sent = undefined;
  }

  noticed(message: SDKMessage): void {
    if (message.type === "assistant" && !message.parent_tool_use_id && !message.error) {
      this.candidate = message.uuid;
    }

    if (message.type === "system" && message.subtype === "compact_boundary") {
      if (message.compact_metadata.trigger === "auto") {
        this.candidate = message.uuid;
      }

      this.send(message.uuid);
    }

    if (message.type === "result") {
      this.send(this.candidate);
    }
  }

  private send(mark: string | undefined): void {
    if (mark !== undefined && mark !== this.sent) {
      this.sent = mark;
      this.sink({ event: "mark", data: { mark } });
    }
  }
}
