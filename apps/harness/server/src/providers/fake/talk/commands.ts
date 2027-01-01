import type { AgentCommand } from "../../../protocol";

import { cacheSeconds } from "../environment";
import { FIRST, type Persona } from "../persona";

const BASE: AgentCommand[] = [
  { name: "play", description: "Play a scenario", hint: "<scenario> [slow]" },
  { name: "review", description: "Review the changes" },
  { name: "clear", description: "Start a new conversation" },
];

const COMPACT: AgentCommand = { name: "compact", description: "Compact the context" };

export const DEPLOY: AgentCommand = {
  name: "deploy",
  description: "Deploy the fake build",
  hint: "[environment]",
};

export type Typed = { name: string; args: string };

export function typed(text: string): Typed | undefined {
  const match = /^\/(\S+)\s*([\s\S]*)$/.exec(text.trim());

  if (!match) {
    return undefined;
  }

  return { name: match[1] ?? "", args: (match[2] ?? "").trim() };
}

export class Commands {
  private known: AgentCommand[];

  constructor({ knowsClear }: Persona = FIRST) {
    this.known = BASE.filter(({ name }) => knowsClear || name !== "clear");

    if (cacheSeconds() !== undefined) {
      this.add(COMPACT);
    }
  }

  list(): AgentCommand[] {
    return [...this.known];
  }

  has(name: string): boolean {
    return this.known.some((command) => command.name === name);
  }

  add(command: AgentCommand): void {
    if (!this.has(command.name)) {
      this.known = [...this.known, command];
    }
  }
}
