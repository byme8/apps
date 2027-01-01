import { join } from "node:path";

import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import { sourcesOf } from "../../../workers/files/sources";
import { Refused } from "../../../workers/laws/shell";
import { startRun } from "../../../workers/run";
import { prepare } from "../../../workers/script";
import { ScriptError } from "../../../workers/strip";
import type { Ended, Policy, Prepared, Run, RunSettings, RunState } from "../../../workers/types";
import type { Sink } from "../../provider";
import type { TaskEnd } from "../../tasks";
import { policyFor } from "../../permissions/policy";
import { type Answer, type Origin, answerOf } from "../shared";
import type { Behind } from "./behind";

const WAIT_MS = 60_000;
const ENDS: Partial<Record<RunState, TaskEnd>> = { ok: "done", stopped: "stopped" };

const NO_FOLDER = "Harness does not know in which folder this call was made, so nothing was run.";
const ENDED = "The session has ended, so nothing was run.";

function answered(value: string, failed: boolean): Answer {
  return { ...answerOf(value), isError: failed };
}

type Limit = { ms: number; sooner: AbortSignal | undefined };

function endOrLimit(run: Run, { ms, sooner }: Limit): Promise<Ended | undefined> {
  return new Promise((resolve) => {
    const goOn = () => resolve(undefined);
    const timer = setTimeout(goOn, ms);

    if (sooner?.aborted) {
      goOn();
    }

    sooner?.addEventListener("abort", goOn, { once: true });

    void run.ended.then((ended) => {
      clearTimeout(timer);
      sooner?.removeEventListener("abort", goOn);
      resolve(ended);
    });
  });
}

function problemOf(error: unknown): string {
  if (error instanceof ScriptError || error instanceof Refused) {
    return `The script did not start: ${error.message}`;
  }

  throw error;
}

export async function scriptProblem(script: string): Promise<string | undefined> {
  try {
    await prepare(script);

    return undefined;
  } catch (error) {
    return problemOf(error);
  }
}

type Asked = { name: string; script: string };
type Place = { id: string; cwd: string; policy: Policy };
type Going = { id: string; name: string; started: number };

export type Reported = { run: string; name: string; report: string };

export type InSession = {
  sink: Sink;
  ask: Ask;
  behind: Behind;
  symbols: boolean;
  tell?: (reported: Reported) => void;
};

export class Workers {
  private readonly running = new Set<Run>();
  private over = false;

  constructor(
    private readonly folder: string,
    readonly runs: RunSettings,
    readonly session: InSession,
  ) {
    session.behind.heldBy(() => this.stop());
  }

  async run(asked: Asked, origin: Origin, sooner?: AbortSignal): Promise<Answer> {
    const { name, script } = asked;
    const { call: id, folder: cwd, agent, signal } = origin;

    if (id === undefined || cwd === undefined) {
      return answered(NO_FOLDER, true);
    }

    const prepared = await prepare(script);
    const policy = await policyFor(this.folder, cwd);

    if (this.over || signal?.aborted) {
      return answered(ENDED, true);
    }

    const started = Date.now();

    const run = this.begin(prepared, { id, cwd, policy });
    const stop = () => void run.stop();

    signal?.addEventListener("abort", stop, { once: true });

    const limit = { ms: this.runs.waitMs ?? WAIT_MS, sooner };
    const ended = await (agent === undefined ? endOrLimit(run, limit) : run.ended);
    const going = ended ? undefined : run.goOn();

    if (going !== undefined) {
      signal?.removeEventListener("abort", stop);
      void this.wakeAfter(run, { id, name, started });

      return answered(going, false);
    }

    const { state, report } = await run.ended;

    signal?.removeEventListener("abort", stop);

    return answered(report, state !== "ok");
  }

  stop(): void {
    this.over = true;
    this.running.forEach((run) => void run.stop());
  }

  private begin(prepared: Prepared, { id, cwd, policy }: Place): Run {
    const run = startRun(prepared, {
      id,
      cwd,
      files: join(this.runs.folder, id),
      policy,
      ...(this.session.symbols ? { sources: sourcesOf(this.session.ask, cwd, id) } : {}),
      onShells: (shells) => this.session.behind.left(shells),
      onEvents: (events) => this.session.sink({ event: "tool", data: { id, run: { events } } }),
    });

    this.running.add(run);
    void run.ended.then(() => this.running.delete(run));

    return run;
  }

  private async wakeAfter(run: Run, going: Going): Promise<void> {
    const { id, name } = going;
    const { behind } = this.session;

    behind.began(going, () => void run.stop());

    const { state, report } = await run.ended;

    behind.ended(id, ENDS[state] ?? "failed");

    if (!this.over && state !== "stopped") {
      await this.report({ run: id, name, report });
    }

    if (!this.over) {
      behind.settled(id);
    }
  }

  private async report(reported: Reported): Promise<void> {
    const { ask, tell } = this.session;

    if (tell) {
      tell(reported);

      return;
    }

    const { failed, text } = await ask.call({ kind: "runEnded", ...reported });

    if (failed) {
      logError("the report of a run", text);
    }
  }
}
