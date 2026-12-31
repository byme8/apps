import type { Sink } from "./provider";

export type Task = {
  id: string;
  kind: "command" | "monitor" | "worker";
  name: string;
  command?: string;
  agent?: string;
  state: "working" | "done" | "failed" | "stopped" | "ended";
  started: number;
  ended?: number;
  until?: number;
};

export type ShellLook = { marks: string[]; before: string };

export type RunningTask = {
  id: string;
  kind: Task["kind"];
  name: string;
  command?: string | undefined;
  agent?: string | undefined;
  longestMs?: number | undefined;
  started?: number | undefined;
};

export type TaskEnd = Exclude<Task["state"], "working">;

function shown(running: RunningTask, started: number): Task {
  const { id, kind, name, command, agent, longestMs } = running;

  return {
    id,
    kind,
    name,
    ...(command ? { command } : {}),
    ...(agent ? { agent } : {}),
    state: "working",
    started,
    ...(longestMs ? { until: started + longestMs } : {}),
  };
}

export class TaskList {
  private readonly tasks = new Map<string, Task>();
  private readonly added = new Set<string>();
  private told = "[]";

  constructor(private readonly sink: Sink) {}

  follow(running: RunningTask[]): void {
    const ids = new Set(running.map(({ id }) => id));

    for (const task of running) {
      const known = this.tasks.get(task.id);

      if (!known || known.state === "working") {
        this.tasks.set(task.id, shown(task, known?.started ?? Date.now()));
      }
    }

    this.endWorking("ended", (id) => !ids.has(id) && !this.added.has(id));
  }

  add(task: RunningTask): void {
    this.added.add(task.id);
    this.tasks.set(task.id, shown(task, task.started ?? Date.now()));
    this.tell();
  }

  ended(id: string, state: TaskEnd, at = Date.now()): void {
    const task = this.tasks.get(id);

    this.added.delete(id);

    if (task && (task.state === "working" || task.state === "ended")) {
      this.tasks.set(id, { ...task, state, ended: at });
      this.tell();
    }
  }

  stopAll(): void {
    this.added.clear();
    this.endWorking("stopped", () => true);
  }

  forgetEnded(): void {
    for (const [id, { state }] of this.tasks) {
      if (state !== "working") {
        this.tasks.delete(id);
      }
    }

    this.tell();
  }

  private endWorking(state: TaskEnd, isOver: (id: string) => boolean): void {
    for (const [id, task] of this.tasks) {
      if (task.state === "working" && isOver(id)) {
        this.tasks.set(id, { ...task, state, ended: Date.now() });
      }
    }

    this.tell();
  }

  private tell(): void {
    const list = [...this.tasks.values()];
    const told = JSON.stringify(list);

    if (told !== this.told) {
      this.told = told;
      this.sink({ event: "tasks", data: { list } });
    }
  }
}
