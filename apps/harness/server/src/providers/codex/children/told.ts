import { z } from "zod";

import type { ToolPatch, ToolStatus } from "../../../protocol";
import type { ItemTold } from "../link/types";

const activity = z.object({
  id: z.string(),
  kind: z.string(),
  agentThreadId: z.string(),
  agentPath: z.string(),
});

const collab = z.object({
  id: z.string(),
  tool: z.string(),
  status: z.string(),
  receiverThreadIds: z.array(z.string()),
  prompt: z.string().nullish(),
});

export type Named = { id: string; name?: string; isNew: boolean };
export type Told = { named: Named[]; row?: ToolPatch };
type NameOf = (id: string) => string | undefined;

const ROOT = "/root";
const MAIN_AGENT = "the main agent";
const SUB_AGENTS = "sub-agents";
const SPAWN = "spawnAgent";
const LONGEST_NAME = 60;

const ACTIVITIES: Partial<Record<string, string>> = {
  started: "Start the sub-agent",
  interacted: "Write to",
  interrupted: "Stop",
};

const TOOLS: Partial<Record<string, string>> = {
  [SPAWN]: "Start the sub-agent",
  sendInput: "Write to",
  resumeAgent: "Resume",
  wait: "Wait for",
  closeAgent: "Stop",
};

const STATUSES: Partial<Record<string, ToolStatus>> = {
  completed: "completed",
  failed: "failed",
};

function nameIn(path: string): string {
  return path === ROOT ? MAIN_AGENT : path.replace(`${ROOT}/`, "");
}

function nameFrom(prompt: string): string {
  const line = prompt.trim().split("\n", 1)[0] ?? "";
  const letters = [...line];

  if (letters.length <= LONGEST_NAME) {
    return line;
  }

  return `${letters.slice(0, LONGEST_NAME).join("").trimEnd()}\u2026`;
}

function activityTold(item: ItemTold, isDone: boolean): Told {
  const { id, kind, agentThreadId, agentPath } = activity.parse(item);
  const name = nameIn(agentPath);
  const named = [{ id: agentThreadId, name, isNew: kind === "started" }];
  const words = ACTIVITIES[kind];

  if (!words) {
    return { named };
  }

  const status = isDone ? "completed" : "inProgress";

  return { named, row: { id, title: `${words} ${name}`, kind: "other", status } };
}

function collabTold(item: ItemTold, nameOf: NameOf): Told {
  const { id, tool, status, receiverThreadIds, prompt } = collab.parse(item);
  const isNew = tool === SPAWN;
  const name = isNew && prompt ? nameFrom(prompt) : undefined;
  const known = receiverThreadIds.map(nameOf).filter((text) => text !== undefined);
  const whom = name ?? (known.join(", ") || SUB_AGENTS);

  return {
    named: receiverThreadIds.map((child) => ({ id: child, isNew, ...(name ? { name } : {}) })),
    row: {
      id,
      title: `${TOOLS[tool] ?? "Work with"} ${whom}`,
      kind: "other",
      status: STATUSES[status] ?? "inProgress",
    },
  };
}

export function childrenTold(item: ItemTold, isDone: boolean, nameOf: NameOf): Told | undefined {
  switch (item.type) {
    case "subAgentActivity":
      return activityTold(item, isDone);
    case "collabAgentToolCall":
      return collabTold(item, nameOf);
    default:
      return undefined;
  }
}
