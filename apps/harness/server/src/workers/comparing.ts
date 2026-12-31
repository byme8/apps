import type { ChangedFile, Changes, FileRules, RunState, Sources } from "./types";

const AFTER_STOP_MS = 5_000;

const NO_ANSWER: Changes = {
  files: [],
  leftOut: 0,
  problem: "Harness did not answer in time after the stop.",
};

const FORBIDDEN = "your permission rules forbid reading it";
const UNKNOWN = "your permission rules could not be read";

function withoutText({ path, address, what }: ChangedFile, withheld: string): ChangedFile {
  return { path, address, what, withheld };
}

export class Comparing {
  private readonly kept: Promise<void> | undefined;
  private hasStarted = false;

  constructor(
    private readonly sources: Sources | undefined,
    private readonly rules: FileRules,
  ) {
    this.kept = sources?.keep();
  }

  async ready(isOver: () => boolean): Promise<boolean> {
    await this.kept;
    this.hasStarted = !isOver();

    return this.hasStarted;
  }

  async changes(state: RunState, settled: () => Promise<void>): Promise<Changes | undefined> {
    const { sources } = this;

    if (!sources) {
      return undefined;
    }

    if (!this.hasStarted) {
      void this.kept?.then(() => sources.compare());

      return undefined;
    }

    const comparison = settled().then(() => sources.compare());
    const changes = await (state === "stopped" ? this.soon(comparison) : comparison);

    if (!changes.files.length && changes.problem === undefined) {
      return undefined;
    }

    const { problem, read } = this.rules;

    const files = changes.files.map((file) => {
      if (problem !== undefined) {
        return withoutText(file, UNKNOWN);
      }

      return read?.(file.path) ? withoutText(file, FORBIDDEN) : file;
    });

    return { ...changes, files };
  }

  private soon(comparison: Promise<Changes>): Promise<Changes> {
    return new Promise((resolve) => {
      const timer = setTimeout(() => resolve(NO_ANSWER), AFTER_STOP_MS);

      void comparison.then((changes) => {
        clearTimeout(timer);
        resolve(changes);
      });
    });
  }
}
