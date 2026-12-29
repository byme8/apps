import { type SessionMessage, getSessionMessages } from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import type { Sink } from "../../provider";
import { fieldsOf, text } from "../fields";
import type { Summary } from "../session/types";

const WAITS_MS = [100, 500, 2_000, 5_000];

export function summaryAfter(chain: SessionMessage[], id: string): string | undefined {
  const own = chain.filter((entry) => !entry.parent_agent_id && !entry.parent_tool_use_id);
  const at = own.findIndex(({ uuid }) => uuid === id);
  const next = at < 0 ? undefined : own[at + 1];

  if (next?.type !== "user") {
    return undefined;
  }

  const { content } = fieldsOf(next.message);
  const blocks = Array.isArray(content) ? content.map((block) => text(fieldsOf(block).text)) : [];
  const said = text(content) ?? blocks.filter((block) => block !== undefined).join("\n\n");

  return said.trim() || undefined;
}

export function summariesIn(chain: SessionMessage[]): Summary[] {
  return chain
    .filter(({ type }) => type === "system")
    .flatMap(({ uuid: id }) => {
      const found = summaryAfter(chain, id);

      return found ? [{ id, text: found }] : [];
    });
}

export class Summaries {
  private isStopped = false;

  constructor(
    private readonly session: () => string,
    private readonly sink: Sink,
  ) {}

  async read(id: string): Promise<void> {
    for (const wait of WAITS_MS) {
      await new Promise((resolve) => setTimeout(resolve, wait));

      const found = await this.look(id);

      if (this.isStopped) {
        return;
      }

      if (found) {
        this.sink({ event: "summary", data: { id, text: found } });

        return;
      }
    }
  }

  private async look(id: string): Promise<string | undefined> {
    try {
      const chain = await getSessionMessages(this.session(), { includeSystemMessages: true });

      return summaryAfter(chain, id);
    } catch (error) {
      logError("the summary of a compaction", error);

      return undefined;
    }
  }

  stop(): void {
    this.isStopped = true;
  }
}
