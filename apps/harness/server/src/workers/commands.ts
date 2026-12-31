import { statSync } from "node:fs";
import { constants } from "node:os";
import { resolve } from "node:path";

import { Hearing } from "./output/hearing";
import { OutputFile } from "./output/writing";
import { endGroups, isAlive, killNow, startShell } from "./processes";
import type { EndedShell, Happening, Outcome, ShellOptions } from "./types";

const TAIL = 4000;
const LINE = 300;
const LAST_WORDS_MS = 1000;
const KILLED = 128 + constants.signals.SIGKILL;
const TOO_LONG = "too long for the script, which got its beginning and end";

export interface CommandRecord {
  number: number;
  text: string;
  characters: number;
  tail: string;
  code?: number;
}

interface Shell {
  pid: number;
  ended?: number;
}

interface Starting {
  record: CommandRecord;
  cwd: string;
  options: ShellOptions;
  parent: number;
}

interface Running {
  record: CommandRecord;
  parent: number;
  began: number;
  child: ReturnType<typeof startShell>;
  broken?: string;
  finish?: (code: number) => void;
  timer?: NodeJS.Timeout | undefined;
}

const isFolder = (path: string) =>
  statSync(path, { throwIfNoEntry: false })?.isDirectory() ?? false;

function breakOff(running: Running, reason: string): void {
  const group = running.child.pid;

  if (running.broken === undefined && group !== undefined) {
    running.broken = reason;
    void endGroups([group]);
  }
}

export class Commands {
  readonly records: CommandRecord[] = [];
  private readonly groups = new Set<number>();
  private readonly started: Shell[] = [];
  private readonly running = new Set<Promise<unknown>>();
  private readonly open = new Map<Hearing, Running>();
  private over = false;

  constructor(
    private readonly cwd: string,
    private readonly files: string,
    private readonly tell: (event: Happening) => void,
  ) {}

  run(text: string, options: ShellOptions, parent: number): Promise<Outcome> {
    const cwd = resolve(this.cwd, options.cwd ?? ".");

    if (this.over) {
      throw new Error("The run has ended.");
    }

    if (!isFolder(cwd)) {
      throw new Error(`There is no folder ${cwd}.`);
    }

    const record = { number: this.records.length + 1, text, characters: 0, tail: "" };

    this.records.push(record);
    this.tell({ type: "command.start", command: record.number, parent, text });

    const outcome = this.start({ record, cwd, options, parent });

    this.running.add(outcome);
    void outcome.finally(() => this.running.delete(outcome));

    return outcome;
  }

  shells(): EndedShell[] {
    const now = Date.now();

    return this.started.map(({ pid, ended }) => ({ pid, ended: ended ?? now }));
  }

  async end(): Promise<void> {
    this.over = true;
    await endGroups([...this.groups]);

    const waited = new Promise((done) => setTimeout(done, LAST_WORDS_MS).unref());

    await Promise.race([Promise.all(this.running), waited]);

    for (const [hearing, running] of this.open) {
      running.finish?.(KILLED);
      hearing.stop();
    }
  }

  killNow(): void {
    this.over = true;
    this.groups.forEach(killNow);
  }

  private start({ record, cwd, options, parent }: Starting): Promise<Outcome> {
    const running: Running = {
      record,
      parent,
      began: Date.now(),
      child: startShell(record.text, cwd, options),
    };

    const { child } = running;

    this.track(child);

    const hearing = this.hear(running);
    const endLate = () => breakOff(running, `was ended after ${options.timeout} ms`);

    running.timer = options.timeout ? setTimeout(endLate, options.timeout) : undefined;

    return new Promise((done) => {
      const finish = (code: number) => {
        if (record.code === undefined) {
          clearTimeout(running.timer);
          done(this.finished(running, code, hearing));
        }
      };

      running.finish = finish;

      child.on("error", (error) => {
        running.broken ??= `did not start (${error.message})`;
        finish(127);
        hearing.stop();
      });

      child.on("exit", (code, name) => {
        const ended = code ?? 128 + (name ? constants.signals[name] : 0);

        void this.rest(running, hearing).then(() => finish(ended));
      });
    });
  }

  private rest(running: Running, hearing: Hearing): Promise<void> {
    const hasFilter = running.record.text.includes(">(");

    if (!hasFilter) {
      clearTimeout(running.timer);
    }

    return hearing.rest(() => hasFilter && running.broken === undefined && !this.over);
  }

  private track(child: Running["child"]): void {
    if (child.pid === undefined) {
      return;
    }

    const shell: Shell = { pid: child.pid };

    this.groups.add(child.pid);
    this.started.push(shell);

    child.once("exit", () => {
      shell.ended = Date.now();
    });
  }

  private hear(running: Running): Hearing {
    const { child, record } = running;

    const hearing: Hearing = new Hearing(new OutputFile(this.files, record.number), child, {
      isWanted: () => running.broken === undefined,
      heard: (part) => this.heard(record, part),
      closed: () => {
        this.open.delete(hearing);
        this.forget(child);
      },
    });

    this.open.set(hearing, running);

    return hearing;
  }

  private forget({ pid, exitCode, signalCode }: Running["child"]): void {
    const hasEnded = exitCode !== null || signalCode !== null;

    if (pid !== undefined && hasEnded && !isAlive(pid)) {
      this.groups.delete(pid);
    }
  }

  private finished(
    { record, parent, began, child, broken }: Running,
    code: number,
    { stdout, stderr }: Hearing,
  ): Outcome {
    record.code = code;
    this.forget(child);

    this.tell({
      type: "command.end",
      command: record.number,
      code,
      ms: Date.now() - began,
      characters: record.characters,
    });

    if (stdout.isCut() || stderr.isCut()) {
      this.tell({ type: "log", step: parent, text: `command ${record.number}: ${TOO_LONG}` });
    }

    return {
      command: record.number,
      code,
      stdout: stdout.text(),
      stderr: stderr.text(),
      ...(broken === undefined ? {} : { broken }),
    };
  }

  private heard(record: CommandRecord, part: string): void {
    record.characters += part.length;
    record.tail = (record.tail + part).slice(-TAIL);

    const line = record.tail
      .trimEnd()
      .split(/[\r\n]/)
      .at(-1);

    if (line && record.code === undefined) {
      this.tell({ type: "command.line", command: record.number, line: line.slice(0, LINE) });
    }
  }
}
