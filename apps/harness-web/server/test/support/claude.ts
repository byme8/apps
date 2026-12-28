import type {
  SDKAssistantMessage,
  SDKMessage,
  SDKUserMessage,
} from "@anthropic-ai/claude-agent-sdk";

import type { Update } from "../../src/protocol";

export const FOLDER = "/harness-test-no-such-folder";

type Block = Record<string, unknown>;

export type Heard = { events: Update[]; sink: (update: Update) => void };

export function recorder(): Heard {
  const events: Update[] = [];

  return { events, sink: (update) => events.push(update) };
}

export function toolUse(id: string, name: string, input: Record<string, unknown>): Block {
  return { type: "tool_use", id, name, input };
}

export function textBlock(text: string): Block {
  return { type: "text", text };
}

export function toolResult(id: string, content: unknown, isError = false): Block {
  return { type: "tool_result", tool_use_id: id, content, is_error: isError };
}

export function userMessage(content: unknown, parent: string | null = null): SDKUserMessage {
  const message = { role: "user", content };

  return { type: "user", message, parent_tool_use_id: parent } as unknown as SDKUserMessage;
}

export function assistant(id: string, content: Block[], parent: string | null = null) {
  const message = { id, role: "assistant", content };

  return {
    type: "assistant",
    uuid: `uuid-${id}`,
    message,
    parent_tool_use_id: parent,
  } as unknown as SDKAssistantMessage;
}

export function streamed(id: string, text: string, parent: string | null = null): SDKMessage[] {
  const start = { type: "message_start", message: { id } };
  const delta = { type: "content_block_delta", index: 0, delta: { type: "text_delta", text } };

  return [
    { type: "stream_event", event: start, parent_tool_use_id: parent },
    { type: "stream_event", event: delta, parent_tool_use_id: parent },
  ] as unknown as SDKMessage[];
}
