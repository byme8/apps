import type { SlashCommand } from "@anthropic-ai/claude-agent-sdk";

import type { AgentCommand } from "../../protocol";

function commandFrom({ name, description, argumentHint }: SlashCommand): AgentCommand {
  const hint = argumentHint?.trim();

  return { name, description, ...(hint ? { hint } : {}) };
}

export function commandsFrom(commands: SlashCommand[]): AgentCommand[] {
  return commands.map(commandFrom);
}
