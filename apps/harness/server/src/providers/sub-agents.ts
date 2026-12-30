import type { SubAgent, SubAgentStep } from "../protocol";
import type { Sink } from "./provider";

export type Begun = {
  id: string;
  name: string;
  kind?: string | undefined;
  prompt?: string | undefined;
  at?: number;
};

export type Progress = { context?: number | undefined; doing?: string | undefined };
export type End = Exclude<SubAgent["state"], "working">;

export class SubAgentList {
  private readonly agents = new Map<string, SubAgent>();

  constructor(private readonly sink: Sink) {}

  has(id: string): boolean {
    return this.agents.has(id);
  }

  nameOf(id: string): string | undefined {
    return this.agents.get(id)?.name;
  }

  did(id: string, step: SubAgentStep): void {
    if (this.has(id)) {
      this.sink({ event: "subAgentStep", data: { id, step } });
    }
  }

  isWorking(id: string): boolean {
    return this.agents.get(id)?.state === "working";
  }

  startOf(id: string): number | undefined {
    return this.agents.get(id)?.started;
  }

  begun({ id, name, kind, prompt, at = Date.now() }: Begun): void {
    const context = this.agents.get(id)?.context;

    this.agents.set(id, {
      id,
      name,
      ...(kind ? { kind } : {}),
      state: "working",
      started: at,
      ...(context ? { context } : {}),
    });

    this.tell();

    if (prompt) {
      this.did(id, { event: "asked", data: { text: prompt } });
    }
  }

  progressed(id: string, { context, doing }: Progress): void {
    const agent = this.agents.get(id);

    if (!agent) {
      return;
    }

    const next: SubAgent = {
      ...agent,
      ...(context ? { context } : {}),
      ...(doing && agent.state === "working" ? { doing } : {}),
    };

    if (next.context !== agent.context || next.doing !== agent.doing) {
      this.agents.set(id, next);
      this.tell();
    }
  }

  ended(id: string, state: End, at = Date.now()): void {
    if (this.isWorking(id)) {
      this.end(id, state, at);
      this.tell();
    }
  }

  stopAll(): void {
    const working = [...this.agents.keys()].filter((id) => this.isWorking(id));
    const at = Date.now();

    for (const id of working) {
      this.end(id, "stopped", at);
    }

    if (working.length > 0) {
      this.tell();
    }
  }

  forgetEnded(): void {
    const ended = [...this.agents.keys()].filter((id) => !this.isWorking(id));

    for (const id of ended) {
      this.agents.delete(id);
    }

    if (ended.length > 0) {
      this.tell();
    }
  }

  private end(id: string, state: End, at: number): void {
    const agent = this.agents.get(id);

    if (agent) {
      const { doing: _, ...rest } = agent;

      this.agents.set(id, { ...rest, state, ended: at });
    }
  }

  private tell(): void {
    this.sink({ event: "subAgents", data: { list: [...this.agents.values()] } });
  }
}
