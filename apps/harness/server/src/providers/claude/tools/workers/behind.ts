import type { EndedShell } from "../../../../workers/types";
import type { RunningTask, TaskEnd } from "../../../tasks";

type Runs = {
  began(task: RunningTask): void;
  ended(id: string, state: TaskEnd): void;
  counted(count: number): void;
  leave(shells: EndedShell[]): void;
};

export class Behind {
  private readonly going = new Map<string, () => void>();
  private readonly owed = new Set<string>();
  private endAll = () => {};

  constructor(private readonly runs: Runs) {}

  heldBy(endAll: () => void): void {
    this.endAll = endAll;
  }

  began(run: { id: string; name: string; started: number }, stop: () => void): void {
    this.going.set(run.id, stop);
    this.owed.add(run.id);
    this.runs.began({ ...run, kind: "worker" });
    this.runs.counted(this.owed.size);
  }

  ended(id: string, state: TaskEnd): void {
    this.going.delete(id);
    this.runs.ended(id, state);
  }

  settled(id: string): void {
    this.owed.delete(id);
    this.runs.counted(this.owed.size);
  }

  left(shells: EndedShell[]): void {
    this.runs.leave(shells);
  }

  stop(id: string): boolean {
    const stop = this.going.get(id);

    stop?.();

    return stop !== undefined;
  }

  stopAll(): void {
    this.endAll();
  }
}
