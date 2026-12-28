import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Room } from "../app";
import { type Lines, readLines } from "./words/lines";

type Child = Bun.Subprocess<"pipe", "pipe", Bun.BunFile>;

export const LOG = "app.log";

const LONGEST_START_MS = 60_000;
const LONGEST_LEAVE_MS = 45_000;
const LAST_WORDS = 2_000;

function lastWords({ root }: Room): string {
  const log = join(root, LOG);

  return existsSync(log) ? readFileSync(log, "utf8").slice(-LAST_WORDS) : "";
}

export class Driver {
  readonly pid: number;
  readonly ended: Promise<number>;
  readonly heard: Lines["heard"];
  readonly hear: Lines["hear"];
  private stopped: Promise<void> | undefined;

  constructor(
    private readonly app: Child,
    private readonly room: Room,
    private readonly clean: () => void,
  ) {
    this.pid = app.pid;
    this.ended = app.exited;

    const { heard, hear } = readLines(app.stdout);

    this.heard = heard;
    this.hear = hear;
  }

  readonly tell = (line: string): void => {
    this.app.stdin.write(`${line}\n`);
    this.app.stdin.flush();
  };

  readonly stop = (): Promise<void> => (this.stopped ??= this.leave(LONGEST_LEAVE_MS, ""));

  readonly kill = async (): Promise<void> => {
    this.app.kill("SIGKILL");
    await this.app.exited;
    this.stopped = Promise.resolve();
    this.clean();
  };

  async address(): Promise<string> {
    const died = this.app.exited.then((code) => {
      throw new Error(`it left with ${code}`);
    });

    try {
      return `http${await Promise.race([this.hear("http", LONGEST_START_MS), died])}`;
    } catch (error) {
      await this.leave(0, `It did not start: ${String(error)}`);
      throw error;
    }
  }

  private async leave(longest: number, why: string): Promise<void> {
    const late = setTimeout(() => this.app.kill("SIGKILL"), longest);

    this.app.stdin.end();

    const code = await this.app.exited;
    const left = this.app.signalCode ?? code;
    const said = lastWords(this.room);

    clearTimeout(late);
    this.clean();

    if (left !== 0 || why !== "") {
      throw new Error(`the app left with ${left}. ${why}\n${said}`);
    }
  }
}
