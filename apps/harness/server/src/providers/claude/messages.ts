import type {
  SDKAssistantMessage,
  SDKCompactBoundaryMessage,
  SDKMessage,
  SDKPartialAssistantMessage,
} from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../provider";
import type { Fields } from "./fields";
import type { ToolCalls } from "./tools/calls";

type StreamEvent = SDKPartialAssistantMessage["event"];
type DeltaEvent = Extract<StreamEvent, { type: "content_block_delta" }>;
type Whole = SDKAssistantMessage["message"];
type Block = Whole["content"][number];

export class Messages {
  private readonly streamed = new Set<string>();
  private streaming = "";

  constructor(
    private readonly calls: ToolCalls,
    private readonly sink: Sink,
  ) {}

  handle(message: SDKMessage): void {
    if (message.type === "user") {
      this.calls.finish(message);
    }

    if (message.type === "stream_event" && !message.parent_tool_use_id) {
      this.part(message.event);
    }

    if (message.type === "assistant" && !message.parent_tool_use_id) {
      this.whole(message);
    }

    if (message.type === "system" && message.subtype === "local_command_output") {
      const { uuid: messageId, content: text } = message;

      this.sink({ event: "text", data: { messageId, text, isOutput: true } });
    }

    if (message.type === "system" && message.subtype === "compact_boundary") {
      this.compacted(message);
    }
  }

  private compacted({ uuid, compact_metadata }: SDKCompactBoundaryMessage): void {
    const { trigger, pre_tokens: before } = compact_metadata;

    this.sink({ event: "compacted", data: { id: uuid, automatic: trigger === "auto", before } });
  }

  private part(event: StreamEvent): void {
    if (event.type === "message_start") {
      this.streaming = event.message.id;
      this.streamed.add(event.message.id);
    }

    if (event.type === "content_block_delta") {
      this.delta(event);
    }
  }

  private delta({ index, delta }: DeltaEvent): void {
    const messageId = `${this.streaming}:${index}`;

    if (delta.type === "text_delta") {
      this.sink({ event: "text", data: { messageId, text: delta.text } });
    }

    if (delta.type === "thinking_delta" && delta.thinking) {
      this.sink({ event: "thought", data: { messageId, text: delta.thinking } });
    }
  }

  private whole(whole: SDKAssistantMessage): void {
    const textIsHandled = this.streamed.has(whole.message.id) || whole.error !== undefined;

    tellBlocks(whole, { calls: this.calls, sink: this.sink, textIsHandled });
  }
}

type Telling = { calls: ToolCalls; sink: Sink; textIsHandled: boolean };

export function tellBlocks(
  { message, uuid }: SDKAssistantMessage,
  { calls, sink, textIsHandled }: Telling,
): void {
  for (const [at, block] of message.content.entries()) {
    if (block.type === "tool_use") {
      calls.begin({ id: block.id, tool: block.name, input: block.input as Fields });
    } else if (!textIsHandled) {
      tellBlock(`${uuid}:${at}`, block, sink);
    }
  }
}

function tellBlock(messageId: string, block: Block, sink: Sink): void {
  if (block.type === "text") {
    sink({ event: "text", data: { messageId, text: block.text } });
  }

  if (block.type === "thinking" && block.thinking) {
    sink({ event: "thought", data: { messageId, text: block.thinking } });
  }
}
