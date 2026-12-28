import type { PlanStep } from "../../../protocol";
import { type Fields, fieldsOf, text } from "../fields";

type Finished = { tool: string; input: Fields; content: unknown; result: unknown };

const TASK_NUMBER = /^Task #(\d+)/;
const PLAN_TOOLS = new Set(["TodoWrite", "TaskCreate", "TaskUpdate", "TaskList", "TaskGet"]);

function progress(status: unknown): PlanStep["progress"] {
  switch (status) {
    case "in_progress":
      return "inProgress";
    case "completed":
      return "completed";
    default:
      return "pending";
  }
}

function taskSaid({ subject }: Fields, content: unknown): Fields {
  const [first] = Array.isArray(content) ? content : [];
  const said = text(content) ?? text(fieldsOf(first).text) ?? "";

  return { id: TASK_NUMBER.exec(said)?.[1], subject };
}

export class Plan {
  private readonly tasks = new Map<string, PlanStep>();

  static keeps(tool: string): boolean {
    return PLAN_TOOLS.has(tool);
  }

  steps(): PlanStep[] {
    return [...this.tasks.values()];
  }

  finished({ tool, input, content, result }: Finished): boolean {
    switch (tool) {
      case "TodoWrite":
        return this.rewrite(input.todos);
      case "TaskCreate":
        return this.create(fieldsOf(result).task ?? taskSaid(input, content));
      case "TaskUpdate":
        return this.update(input);
      default:
        return false;
    }
  }

  private rewrite(todos: unknown): boolean {
    if (!Array.isArray(todos)) {
      return false;
    }

    this.tasks.clear();

    for (const [at, todo] of (todos as Fields[]).entries()) {
      const step = { text: text(todo.content) ?? "", progress: progress(todo.status) };

      this.tasks.set(String(at), step);
    }

    return true;
  }

  private create(task: unknown): boolean {
    const { id, subject } = fieldsOf(task);

    if (id === undefined || typeof subject !== "string") {
      return false;
    }

    this.tasks.set(String(id), { text: subject, progress: "pending" });

    return true;
  }

  private update({ taskId, subject, status }: Fields): boolean {
    const id = String(taskId);
    const task = this.tasks.get(id);

    if (!task) {
      return false;
    }

    if (status === "deleted") {
      return this.tasks.delete(id);
    }

    this.tasks.set(id, {
      text: text(subject) ?? task.text,
      progress: status === undefined ? task.progress : progress(status),
    });

    return true;
  }
}
