import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { EventEmitter } from "node:events";
import type { Readable, Writable } from "node:stream";

import type { SpawnOptions, SpawnedProcess } from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../provider";
import type { ShellLook } from "../tasks";

const LOOK: ShellLook = { marks: ["/shell-snapshots/", "pwd -P >| "], before: "eval '" };
const LAST_WORDS_MS = 200;

class AgentProcess extends EventEmitter implements SpawnedProcess {
  readonly stdin: Writable;
  readonly stdout: Readable;

  constructor(private readonly child: ChildProcessWithoutNullStreams) {
    super();
    this.stdin = child.stdin;
    this.stdout = child.stdout;

    const silent = new Promise((resolve) => {
      child.stderr.once("close", resolve);
    });

    child.on("error", (error) => this.emit("error", error));

    child.on("exit", (code, signal) => {
      const waited = new Promise((resolve) => {
        setTimeout(resolve, LAST_WORDS_MS);
      });

      void Promise.race([silent, waited]).then(() => this.emit("exit", code, signal));
    });
  }

  get killed(): boolean {
    return this.child.killed;
  }

  get exitCode(): number | null {
    return this.child.exitCode;
  }

  get signalCode(): NodeJS.Signals | null {
    return this.child.signalCode;
  }

  kill(signal: NodeJS.Signals): boolean {
    return this.child.kill(signal);
  }
}

export function announcing(
  sink: Sink,
  complained: (said: string) => void,
): (options: SpawnOptions) => SpawnedProcess {
  return ({ command, args, cwd, env, signal }) => {
    const child = spawn(command, args, {
      cwd,
      env,
      signal,
      stdio: ["pipe", "pipe", "pipe"],
      windowsHide: true,
    });

    child.stderr.setEncoding("utf8").on("data", complained);

    if (child.pid !== undefined) {
      sink({ event: "process", data: { pid: child.pid, look: LOOK } });
    }

    return new AgentProcess(child);
  };
}
