import type { SessionMessage } from "@anthropic-ai/claude-agent-sdk";

import { type Compared, type Link, compared, forked } from "../../compare";
import type { Known } from "../../provider";
import { fieldsOf, text } from "../fields";
import { saidIn } from "./said";

export const WHY_MISSING =
  "Claude Code deletes conversations after 30 days unless its settings say otherwise.";

function isWritten(content: unknown): boolean {
  if (typeof content === "string") {
    return saidIn(content)?.kind === "message";
  }

  const blocks = Array.isArray(content) ? content.map(fieldsOf) : [];

  return blocks.some(
    (block) =>
      block.type === "image" ||
      (block.type === "text" && saidIn(text(block.text) ?? "")?.kind === "message"),
  );
}

function linksOf(chain: SessionMessage[]): Link[] {
  const own = chain.filter((entry) => !entry.parent_agent_id && !entry.parent_tool_use_id);
  const startsCompacted = own[0]?.type === "system";

  return own.map(({ type, uuid, message }, at) => {
    const isSummary = startsCompacted && at === 1;
    const isMessage = type === "user" && !isSummary && isWritten(fieldsOf(message).content);

    return { uuid, isMessage };
  });
}

export function compare(chain: SessionMessage[], known: Known): Compared {
  return compared(linksOf(chain), known, WHY_MISSING);
}

export function compareForFork(chain: SessionMessage[], known: Known): Compared {
  return forked(linksOf(chain), known, WHY_MISSING);
}
