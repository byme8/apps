import type { ChildProcessWithoutNullStreams } from "node:child_process";

import { endOf } from "../text";

type Exited = (code: number | null, signal: NodeJS.Signals | null) => void;

const LAST_WORDS_MS = 200;
const STDERR_KEPT = 16 * 1024;

export class Stderr {
  private said = "";

  readonly add = (said: string): void => {
    this.said = endOf(this.said + said, STDERR_KEPT);
  };

  text(): string {
    return this.said.trim();
  }
}

export function within(wait: number, work: Promise<unknown>): Promise<unknown> {
  return Promise.race([work, new Promise((resolve) => setTimeout(resolve, wait))]);
}

export function onExit(child: ChildProcessWithoutNullStreams, exited: Exited): void {
  const silent = new Promise((resolve) => {
    child.stderr.once("close", resolve);
  });

  child.on("exit", (code, signal) => {
    const waited = new Promise((resolve) => {
      setTimeout(resolve, LAST_WORDS_MS);
    });

    void Promise.race([silent, waited]).then(() => exited(code, signal));
  });
}
