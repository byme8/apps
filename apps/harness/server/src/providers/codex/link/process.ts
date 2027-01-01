import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";

import { onExit, within } from "../../process";
import type { Sink } from "../../provider";
import type { ShellLook } from "../../tasks";
import { Lines } from "./lines";

export type Starting = {
  cli: string;
  folder: string;
  sink: Sink;
  complained: (said: string) => void;
  told: (line: string) => void;
  ended: (reason: string) => void;
};

const LOOK: ShellLook = { marks: ["/shell_snapshots/"], before: "' -c '" };
const EXIT_WAIT_MS = 500;

export class AppServer {
  private readonly child: ChildProcessWithoutNullStreams;
  private readonly exited: Promise<void>;

  constructor({ cli, folder, sink, complained, told, ended }: Starting) {
    this.child = spawn(cli, ["app-server"], {
      cwd: folder,
      stdio: ["pipe", "pipe", "pipe"],
      windowsHide: true,
    });

    this.child.stdin.on("error", () => undefined);
    this.child.stdout.setEncoding("utf8").on("data", new Lines(told).add);
    this.child.stderr.setEncoding("utf8").on("data", complained);

    this.exited = new Promise((resolve) => {
      const end = (reason: string) => {
        resolve();
        ended(reason);
      };

      this.child.on("error", (error) => end(error.message));

      onExit(this.child, (code, signal) => {
        end(`Codex has ended with ${signal ?? `the code ${code ?? "unknown"}`}.`);
      });
    });

    if (this.child.pid !== undefined) {
      sink({ event: "process", data: { pid: this.child.pid, look: LOOK } });
    }
  }

  write(message: object): void {
    this.child.stdin.write(`${JSON.stringify(message)}\n`);
  }

  async close(): Promise<void> {
    this.child.stdin.end();
    await within(EXIT_WAIT_MS, this.exited);
    this.child.kill("SIGKILL");
  }
}
