import type { ChildProcess } from "node:child_process";
import { mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { logError } from "../log";
import { Answering } from "./answering";
import { Commands } from "./commands";
import { Comparing } from "./comparing";
import { EventGroups } from "./groups";
import { startWorker } from "./processes";
import { reportOf, stillRunning, type Told } from "./report";
import { FILE } from "./script";
import { Story } from "./steps";
import type {
  Ended,
  Failure,
  FromWorker,
  Happening,
  Prepared,
  Run,
  RunOptions,
  RunState,
  ToWorker,
} from "./types";

type Ending = Pick<Told, "state" | "ms" | "changes" | "result" | "failure">;

const COMPLAINT = 500;
const live = new Set<Runner>();

process.on("exit", () => live.forEach((runner) => runner.killNow()));

class Runner implements Run {
  readonly ended: Promise<Ended>;
  private readonly began = Date.now();
  private readonly story = new Story();
  private readonly events: EventGroups;
  private readonly commands: Commands;
  private readonly child: ChildProcess;
  private readonly answering: Answering;
  private settle!: (ended: Ended) => void;
  private readonly comparing: Comparing;
  private finishing = false;
  private isTold = false;
  private hasGoneOn = false;
  private complaint = "";

  constructor(
    private readonly prepared: Prepared,
    private readonly options: RunOptions,
  ) {
    const { cwd, files } = options;

    this.ended = new Promise((done) => {
      this.settle = done;
    });

    mkdirSync(files, { recursive: true, mode: 0o700 });
    writeFileSync(join(files, FILE), prepared.script, { mode: 0o600 });

    this.events = new EventGroups(options.onEvents);
    this.commands = new Commands(cwd, files, (event) => this.tell(event));

    this.answering = new Answering(options, this.commands, {
      send: (message) => this.send(message),
      tell: (event) => this.tell(event),
      isOver: () => this.finishing,
      halt: (message) => void this.finish("refused", { failure: { message, refused: true } }),
    });

    this.comparing = new Comparing(options.sources, options.policy.fileRules);

    this.child = startWorker(files, options.program);
    live.add(this);
    this.watchChild();
  }

  isIn(files: string): boolean {
    return this.options.files === files;
  }

  goOn(): string | undefined {
    if (this.finishing) {
      return undefined;
    }

    this.hasGoneOn = true;

    const { story, commands, options } = this;
    const ms = Date.now() - this.began;

    return stillRunning({ id: options.id, ms, story, commands: commands.records });
  }

  stop(): Promise<Ended> {
    return this.finish("stopped");
  }

  killNow(): void {
    this.child.kill("SIGKILL");
    this.commands.killNow();
  }

  private watchChild(): void {
    this.child.stderr?.setEncoding("utf8").on("data", (said: string) => {
      this.complaint = (this.complaint + said).slice(-COMPLAINT);
    });

    this.child.on("message", (message) => this.heard(message as FromWorker));
    this.child.on("error", (error) => this.fail(`The worker did not start: ${error.message}`));

    this.child.on("close", (code, signal) =>
      this.fail(`The worker's process ended by itself (${signal ?? code}). ${this.complaint}`),
    );
  }

  private tell(event: Happening): void {
    if (this.isTold) {
      return;
    }

    this.story.take(event);
    this.events.add(event);
  }

  private send(message: ToWorker): void {
    if (this.child.connected) {
      this.child.send(message, () => {});
    }
  }

  private heard(message: FromWorker): void {
    if (this.finishing) {
      return;
    }

    switch (message.type) {
      case "ready":
        void this.start();
        break;

      case "event":
        this.tell(message.event);
        break;

      case "call":
        void this.answering.answer(message.call, message.step, message.request);
        break;

      case "done":
        void this.finish("ok", message.result === undefined ? {} : { result: message.result });
        break;

      case "failed": {
        const { failure } = message;

        void this.finish(failure.refused ? "refused" : "failed", { failure });
        break;
      }
    }
  }

  private async start(): Promise<void> {
    const { code, lines } = this.prepared;
    const { cwd, files } = this.options;

    if (await this.comparing.ready(() => this.finishing)) {
      this.send({ type: "start", code, cwd, files, ...(lines ? { lines } : {}) });
    }
  }

  private fail(message: string): void {
    void this.finish("failed", { failure: { message: message.trim(), refused: false } });
  }

  private markEnd(): void {
    const now = new Date();

    try {
      utimesSync(this.options.files, now, now);
    } catch (error) {
      logError("the folder of a run", error);
    }
  }

  private async finish(
    state: RunState,
    outcome: { result?: string; failure?: Failure } = {},
  ): Promise<Ended> {
    if (this.finishing) {
      return this.ended;
    }

    this.finishing = true;
    this.child.kill("SIGKILL");

    const ending = this.commands.end();

    this.options.onShells?.(this.commands.shells());
    await ending;
    this.story.leftOpen().forEach((event) => this.tell(event));

    const ms = Date.now() - this.began;
    const changes = await this.comparing.changes(state, () => this.answering.settled());

    if (changes) {
      this.tell({ type: "changed", ...changes });
    }

    this.conclude({ state, ms, changes, ...outcome });

    return this.ended;
  }

  private conclude(ending: Ending): void {
    const { state, ms, result, failure } = ending;

    this.tell({
      type: "end",
      state,
      ms,
      ...(result === undefined ? {} : { result }),
      ...(failure ? { error: failure.message } : {}),
    });

    this.isTold = true;
    this.events.flush();
    this.markEnd();
    live.delete(this);

    this.settle({
      state,
      ms,
      report: reportOf({
        id: this.options.id,
        isNamed: this.hasGoneOn,
        story: this.story,
        commands: this.commands.records,
        ...ending,
      }),
    });
  }
}

export function isRunning(files: string): boolean {
  return [...live].some((runner) => runner.isIn(files));
}

export function startRun(prepared: Prepared, options: RunOptions): Run {
  return new Runner(prepared, options);
}
