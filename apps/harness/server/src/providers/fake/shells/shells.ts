import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { createInterface } from "node:readline";

import type { Sink } from "../../provider";
import { type RunningTask, type ShellLook, type TaskEnd, TaskList } from "../../tasks";
import { HOST } from "./host";

type Exited = { id: string; code: number | null };

const MARK = "/harness-fake-shell/";
const LOOK: ShellLook = { marks: [MARK], before: "eval '" };

function wrapped(command: string): string {
  const quoted = command.replaceAll("'", `'"'"'`);

  return `: ${MARK}; eval '${quoted}' < /dev/null`;
}

export class Shells {
  private readonly list: TaskList;
  private readonly waiting = new Map<string, () => void>();
  private host: ChildProcessWithoutNullStreams | undefined;
  private running: RunningTask[] = [];
  private readonly runs = new Map<string, () => void>();
  private last = 0;

  constructor(
    private readonly sink: Sink,
    private readonly folder: string,
  ) {
    this.list = new TaskList(sink);
  }

  run(command: string): Promise<void> {
    this.last += 1;

    const id = `shell-${this.last}`;

    this.ask({ id, command: wrapped(command) });

    return new Promise((resolve) => {
      this.waiting.set(id, resolve);
    });
  }

  begin(task: RunningTask, command = task.command): void {
    this.running.push(task);
    this.list.follow(this.running);

    if (command) {
      this.ask({ id: task.id, command: wrapped(command) });
    }
  }

  beginRun(run: { id: string; name: string; started: number }, stop: () => void): void {
    this.runs.set(run.id, stop);
    this.list.add({ ...run, kind: "worker" });
  }

  endRun(id: string, state: TaskEnd): void {
    this.runs.delete(id);
    this.list.ended(id, state);
  }

  stop(id: string): void {
    const stopRun = this.runs.get(id);

    if (stopRun) {
      stopRun();

      return;
    }

    this.left(id);
    this.list.ended(id, "stopped");
    this.ask({ id, stop: true });
  }

  forgetEnded(): void {
    this.list.forgetEnded();
  }

  close(): void {
    this.running = [];
    this.host?.stdin.end();
    this.host = undefined;
    this.waiting.forEach((resolve) => resolve());
    this.waiting.clear();
    this.runs.forEach((stop) => stop());
    this.list.stopAll();
  }

  private ask(asked: object): void {
    this.host ??= this.started();
    this.host.stdin.write(`${JSON.stringify(asked)}\n`);
  }

  private started(): ChildProcessWithoutNullStreams {
    const host = spawn(process.execPath, ["-e", HOST], { cwd: this.folder, windowsHide: true });

    createInterface({ input: host.stdout }).on("line", (line) => {
      this.exited(JSON.parse(line) as Exited);
    });

    host.stdin.on("error", () => undefined);
    host.stderr.resume();

    if (host.pid !== undefined) {
      this.sink({ event: "process", data: { pid: host.pid, look: LOOK } });
    }

    return host;
  }

  private exited({ id, code }: Exited): void {
    this.waiting.get(id)?.();
    this.waiting.delete(id);
    this.left(id);
    this.list.ended(id, code === 0 ? "done" : "failed");
  }

  private left(id: string): void {
    this.running = this.running.filter((task) => task.id !== id);
  }
}
