import type {
  SDKAssistantMessage,
  SDKMessage,
  SDKTaskNotificationMessage,
  SDKTaskStartedMessage,
  SDKTaskUpdatedMessage,
  SDKUserMessage,
} from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../../provider";
import { type End, SubAgentList } from "../../sub-agents";
import { AgentSteps } from "./agent-steps";
import { AGENT_TASKS } from "./background";

const ENDS_OF_PATCH: Partial<Record<string, End>> = {
  completed: "done",
  failed: "failed",
  killed: "stopped",
};

const ENDS_OF_NOTICE: Record<SDKTaskNotificationMessage["status"], End> = {
  completed: "done",
  failed: "failed",
  stopped: "stopped",
};

export class SubAgents {
  private readonly runs = new Map<string, string>();
  private readonly steps = new Map<string, AgentSteps>();
  private readonly list: SubAgentList;

  constructor(
    sink: Sink,
    private readonly folder: string,
  ) {
    this.list = new SubAgentList(sink);
  }

  noticed(message: SDKMessage): void {
    if (message.type === "assistant" || message.type === "user") {
      this.forwarded(message);
    }

    if (message.type !== "system") {
      return;
    }

    switch (message.subtype) {
      case "task_started":
        this.started(message);
        break;
      case "task_progress":
        if (this.isOfRun(message)) {
          this.list.progressed(message.task_id, {
            context: message.usage.total_tokens,
            doing: message.description,
          });
        }

        break;
      case "task_updated":
        this.updated(message);
        break;
      case "task_notification":
        if (this.isOfRun(message)) {
          this.list.progressed(message.task_id, { context: message.usage?.total_tokens });
          this.list.ended(message.task_id, ENDS_OF_NOTICE[message.status]);
        }

        break;
      default:
    }
  }

  nameOf(id: string): string | undefined {
    return this.list.nameOf(id);
  }

  begin(): void {
    this.list.forgetEnded();

    for (const id of this.steps.keys()) {
      if (!this.list.has(id)) {
        this.steps.delete(id);
      }
    }
  }

  stopped(): void {
    this.list.stopAll();
  }

  private forwarded(message: SDKAssistantMessage | SDKUserMessage): void {
    const id = message.agent_id;

    if (id === undefined || !this.list.has(id)) {
      return;
    }

    let steps = this.steps.get(id);

    if (!steps) {
      steps = new AgentSteps(this.folder, (step) => this.list.did(id, step));
      this.steps.set(id, steps);
    }

    steps.noticed(message);
  }

  private started(message: SDKTaskStartedMessage): void {
    const { task_id: id, task_type, ambient, description, subagent_type, prompt } = message;

    if (ambient || !task_type || !AGENT_TASKS.has(task_type) || this.isLate(message)) {
      return;
    }

    this.runs.set(id, message.run_id ?? "");
    this.list.begun({ id, name: description, kind: subagent_type, prompt });
  }

  private updated(message: SDKTaskUpdatedMessage): void {
    const { status, end_time } = message.patch;
    const end = status ? ENDS_OF_PATCH[status] : undefined;

    if (end && this.isOfRun(message)) {
      this.list.ended(message.task_id, end, end_time);
    }
  }

  private isOfRun(message: { task_id: string; run_id?: string }): boolean {
    return this.runs.has(message.task_id) && !this.isLate(message);
  }

  private isLate({ task_id, run_id }: { task_id: string; run_id?: string }): boolean {
    const shown = this.runs.get(task_id);

    return shown !== undefined && run_id !== undefined && run_id < shown;
  }
}
