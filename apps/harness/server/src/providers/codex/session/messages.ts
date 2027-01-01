import { z } from "zod";

import { log } from "../../../log";
import type { Sink } from "../../provider";
import { type ItemTold, messageDelta, thoughtDelta } from "../link/types";

type Said = "text" | "thought";

const agentMessage = z.object({ id: z.string(), text: z.string() });

const reasoning = z.object({
  id: z.string(),
  summary: z.array(z.string()),
  content: z.array(z.string()).nullish(),
});

export class Messages {
  private readonly streamed = new Map<string, string>();

  constructor(private readonly sink: Sink) {}

  messagePart(params: unknown): void {
    const { itemId, delta } = messageDelta.parse(params);

    this.part("text", itemId, delta);
  }

  thoughtPart(params: unknown): void {
    const { itemId, delta, summaryIndex } = thoughtDelta.parse(params);

    this.part("thought", `${itemId}:${summaryIndex}`, delta);
  }

  messageStarted(item: ItemTold): void {
    const { id, text } = agentMessage.parse(item);

    this.part("text", id, text);
  }

  messageEnded(item: ItemTold): void {
    const { id, text } = agentMessage.parse(item);

    this.whole("text", id, text);
  }

  thoughtEnded(item: ItemTold): void {
    const { id, summary, content } = reasoning.parse(item);
    const parts = summary.length > 0 ? summary : (content ?? []);

    for (const [at, text] of parts.entries()) {
      this.whole("thought", `${id}:${at}`, text);
    }
  }

  private part(event: Said, messageId: string, text: string): void {
    if (text) {
      this.streamed.set(messageId, (this.streamed.get(messageId) ?? "") + text);
      this.sink({ event, data: { messageId, text } });
    }
  }

  private whole(event: Said, messageId: string, text: string): void {
    const told = this.streamed.get(messageId) ?? "";

    if (text.startsWith(told)) {
      this.part(event, messageId, text.slice(told.length));
    } else {
      log(`codex: a completed ${event} differs from its parts`);
    }

    this.streamed.delete(messageId);
  }
}
