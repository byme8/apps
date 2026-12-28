import type { SDKAssistantMessage, SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import type { SubAgentStep } from "../../../protocol";
import type { Sink } from "../../provider";
import { tellBlocks } from "../messages";
import { ToolCalls } from "../tools/calls";

export class AgentSteps {
  private readonly calls: ToolCalls;
  private readonly sink: Sink;

  constructor(folder: string, tell: (step: SubAgentStep) => void) {
    this.sink = (update) => {
      switch (update.event) {
        case "text":
        case "thought":
        case "tool":
        case "plan":
          tell(update);
          break;
        default:
      }
    };

    this.calls = new ToolCalls(folder, this.sink);
  }

  noticed(message: SDKAssistantMessage | SDKUserMessage): void {
    if (message.type === "user") {
      this.calls.finish(message);
    } else {
      tellBlocks(message, { calls: this.calls, sink: this.sink, textIsHandled: false });
    }
  }
}
