import { join } from "node:path";

import type { HookCallback } from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../../log";
import type { Ask } from "../../../../protocol";
import { sourcesOf } from "../../../../workers/files/sources";
import { Refused } from "../../../../workers/laws/shell";
import { startRun } from "../../../../workers/run";
import { prepare } from "../../../../workers/script";
import { ScriptError } from "../../../../workers/strip";
import type {
  Ended,
  Policy,
  Prepared,
  Run,
  RunSettings,
  RunState,
} from "../../../../workers/types";
import type { Sink } from "../../../provider";
import type { TaskEnd } from "../../../tasks";
import { fieldsOf, text } from "../../fields";
import { policyFor } from "../policy";
import { Folders, callId } from "../symbols";
import type { Behind } from "./behind";

const WAIT_MS = 60_000;
const ENDS: Partial<Record<RunState, TaskEnd>> = { ok: "done", stopped: "stopped" };

const NO_FOLDER = "Harness does not know in which folder this call was made, so nothing was run.";
const ENDED = "The session has ended, so nothing was run.";

function answered(value: string, failed: boolean) {
  return { content: [{ type: "text" as const, text: value }], isError: failed };
}

function endOrLimit(run: Run, limit: number): Promise<Ended | undefined> {
  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(undefined), limit);

    void run.ended.then((ended) => {
      clearTimeout(timer);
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

type Asked = { name: string; script: string };
type Place = { id: string; cwd: string; policy: Policy };
type Going = { id: string; name: string; started: number };

export type InSession = {
  sink: Sink;
  ask: Ask;
  behind: Behind;
  symbols: boolean;
};

export class Workers {
  private readonly folders = new Folders();
  private readonly ofSubAgents = new Set<string>();
  private readonly running = new Set<Run>();
  private over = false;

  constructor(
    private readonly folder: string,
    private readonly runs: RunSettings,
    private readonly session: InSession,
  ) {
    session.behind.heldBy(() => this.stop());
  }

  readonly check: HookCallback = async (input, id, options) => {
    if (input.hook_event_name !== "PreToolUse") {
      return {};
    }

    try {
      await prepare(text(fieldsOf(input.tool_input).script) ?? "");
    } catch (error) {
      return {
        hookSpecificOutput: {
          hookEventName: "PreToolUse",
          permissionDecision: "deny",
          permissionDecisionReason: problemOf(error),
        },
      };
    }

    if (input.agent_id !== undefined) {
      this.ofSubAgents.add(input.tool_use_id);
    }

    return this.folders.note(input, id, options);
  };

  async run({ name, script }: Asked, extra: unknown) {
    const id = callId(extra);
    const cwd = this.folders.take(extra);

    if (id === undefined || cwd === undefined) {
      return answered(NO_FOLDER, true);
    }

    const mustWait = this.ofSubAgents.delete(id);
    const prepared = await prepare(script);
    const policy = await policyFor(this.folder, cwd);
    const { signal } = extra as { signal?: AbortSignal };

    if (this.over || signal?.aborted) {
      return answered(ENDED, true);
    }

    const started = Date.now();

    const run = this.begin(prepared, { id, cwd, policy });
    const stop = () => void run.stop();

    signal?.addEventListener("abort", stop, { once: true });

    const ended = mustWait ? await run.ended : await endOrLimit(run, this.runs.waitMs ?? WAIT_MS);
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
    const { behind, ask } = this.session;

    behind.began(going, () => void run.stop());

    const { state, report } = await run.ended;

    behind.ended(id, ENDS[state] ?? "failed");

    if (!this.over && state !== "stopped") {
      const { failed, text } = await ask.call({ kind: "runEnded", run: id, name, report });

      if (failed) {
        logError("the report of a run", text);
      }
    }

    if (!this.over) {
      behind.settled(id);
    }
  }
}
