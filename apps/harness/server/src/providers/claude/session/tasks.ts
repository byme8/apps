import type { SDKBackgroundTasksChangedMessage, SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../../provider";
import { type RunningTask, type TaskEnd, TaskList } from "../../tasks";
import type { Fields } from "../fields";
import { AGENT_TASKS } from "./background";

type Live = SDKBackgroundTasksChangedMessage["tasks"][number];
type Call = { tool: string; input: Fields };

const MONITOR = "Monitor";
const STARTING_TOOLS = new Set(["Bash", "PowerShell", MONITOR]);
const LONGEST_MONITOR_MS = 300_000;

const ENDS: Partial<Record<string, TaskEnd>> = {
  completed: "done",
  failed: "failed",
  killed: "stopped",
  stopped: "stopped",
};

function textOf(value: unknown): string | undefined {
  return typeof value === "string" && value !== "" ? value : undefined;
}

function addressIn(input: Fields): string | undefined {
  const { ws } = input;

  return typeof ws === "object" && ws !== null && "url" in ws ? textOf(ws.url) : undefined;
}

export class Tasks {
  private readonly calls = new Map<string, Call>();
  private readonly callsOfTasks = new Map<string, string>();
  private live: Live[] = [];
  private readonly list: TaskList;

  constructor(
    sink: Sink,
    private readonly nameOf: (subAgent: string) => string | undefined,
  ) {
    this.list = new TaskList(sink);
  }

  noticed(message: SDKMessage): void {
    if (message.type === "assistant") {
      this.called(message.message.content);
    }

    if (message.type !== "system") {
      return;
    }

    switch (message.subtype) {
      case "task_started":
        if (message.tool_use_id) {
          this.callsOfTasks.set(message.task_id, message.tool_use_id);
          this.follow();
        }

        break;
      case "background_tasks_changed":
        this.live = message.tasks.filter(({ task_type }) => !AGENT_TASKS.has(task_type));
        this.follow();
        break;
      case "task_updated":
        this.ended(message.task_id, message.patch.status, message.patch.end_time);
        break;
      case "task_notification":
        this.ended(message.task_id, message.status);
        break;
      default:
    }
  }

  begin(): void {
    const live = new Set(this.live.map(({ task_id }) => task_id));
    const calls = new Set<string>();

    for (const [task, call] of this.callsOfTasks) {
      if (live.has(task)) {
        calls.add(call);
      } else {
        this.callsOfTasks.delete(task);
      }
    }

    for (const call of this.calls.keys()) {
      if (!calls.has(call)) {
        this.calls.delete(call);
      }
    }

    this.list.forgetEnded();
  }

  add(task: RunningTask): void {
    this.list.add(task);
  }

  addedEnded(id: string, state: TaskEnd): void {
    this.list.ended(id, state);
  }

  lost(): void {
    this.live = [];
    this.list.stopAll();
  }

  private called(content: { type: string }[]): void {
    for (const block of content as ({ type: string } & Record<string, unknown>)[]) {
      const { type, id, name, input } = block;

      if (type === "tool_use" && typeof name === "string" && STARTING_TOOLS.has(name)) {
        this.calls.set(String(id), { tool: name, input: input as Fields });
      }
    }
  }

  private follow(): void {
    this.list.follow(this.live.flatMap((task) => this.running(task) ?? []));
  }

  private running(task: Live): RunningTask | undefined {
    const { task_id: id, task_type, description, parent_task_id, ambient } = task;
    const call = this.calls.get(this.callsOfTasks.get(id) ?? "");

    if (ambient && !call) {
      return undefined;
    }

    const input = call?.input ?? {};
    const isMonitor = call?.tool === MONITOR || task_type.includes("monitor");
    const longest = typeof input.timeout_ms === "number" ? input.timeout_ms : LONGEST_MONITOR_MS;

    return {
      id,
      kind: isMonitor ? "monitor" : "command",
      name: textOf(input.description) ?? description,
      command: textOf(input.command) ?? addressIn(input),
      agent: parent_task_id ? this.nameOf(parent_task_id) : undefined,
      longestMs: isMonitor && call ? longest : undefined,
    };
  }

  private ended(id: string, status: string | undefined, at?: number): void {
    const end = status ? ENDS[status] : undefined;

    if (end) {
      this.list.ended(id, end, at);
    }
  }
}
