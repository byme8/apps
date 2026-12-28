import type { UUID } from "node:crypto";

import type { SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Image, Message } from "../../provider";

type Content = SDKUserMessage["message"]["content"];
type Block = Exclude<Content, string>[number];
type Source = Extract<Extract<Block, { type: "image" }>["source"], { type: "base64" }>;

function imageBlock({ mime, data }: Image): Block {
  const source: Source = { type: "base64", media_type: mime as Source["media_type"], data };

  return { type: "image", source };
}

function contentOf({ text, images, context }: Message): Content {
  if (images.length === 0 && !context) {
    return text;
  }

  const before: Block[] = context ? [{ type: "text", text: context }] : [];
  const written: Block[] = text.trim() ? [{ type: "text", text }] : [];

  return [...before, ...images.map(imageBlock), ...written];
}

export function userMessage(message: Message): SDKUserMessage {
  return {
    type: "user",
    message: { role: "user", content: contentOf(message) },
    parent_tool_use_id: null,
    uuid: message.uuid as UUID,
  };
}

export class Input implements AsyncIterable<SDKUserMessage> {
  private readonly waiting: SDKUserMessage[] = [];
  private wake: (() => void) | undefined;
  private ended = false;

  push(message: SDKUserMessage): void {
    this.waiting.push(message);
    this.wake?.();
  }

  end(): void {
    this.ended = true;
    this.wake?.();
  }

  async *[Symbol.asyncIterator](): AsyncGenerator<SDKUserMessage> {
    while (true) {
      const next = this.waiting.shift();

      if (next) {
        yield next;
      } else if (this.ended) {
        return;
      } else {
        await this.woken();
      }
    }
  }

  private woken(): Promise<void> {
    return new Promise((resolve) => {
      this.wake = resolve;
    });
  }
}
