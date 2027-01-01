import { resolve } from "node:path";

import type { Commands } from "./commands";
import { Halted } from "./files/indexed";
import { onFiles } from "./files/requests";
import { checkCommand } from "./laws/guard";
import { topOf } from "./laws/paths";
import { Refused } from "./laws/shell";
import type { Happening, Request, RunOptions, ToWorker } from "./types";

type Way = {
  send(message: ToWorker): void;
  tell(event: Happening): void;
  isOver(): boolean;
  halt(message: string): void;
};

export class Answering {
  private readonly project: Promise<string>;
  private readonly onDisk = new Set<Promise<unknown>>();

  constructor(
    private readonly options: RunOptions,
    private readonly commands: Commands,
    private readonly way: Way,
  ) {
    this.project = topOf(options.cwd);
  }

  async settled(): Promise<void> {
    await Promise.allSettled(this.onDisk);
  }

  async answer(call: number, step: number, request: Request): Promise<void> {
    try {
      this.way.send({ type: "answer", call, value: await this.carryOut(step, request) });
    } catch (error) {
      const { message } = error as Error;
      const refused = error instanceof Refused;

      if (refused && !this.way.isOver()) {
        const what = request.do === "sh" ? request.command : `${request.do} ${request.file}`;

        this.way.tell({ type: "refused", parent: step, what, reason: message });

        if (error instanceof Halted) {
          this.way.halt(message);

          return;
        }
      }

      this.way.send({ type: "failure", call, failure: { message, refused } });
    }
  }

  private async carryOut(step: number, request: Request): Promise<unknown> {
    const { cwd, files, policy, sources } = this.options;
    const project = await this.project;

    switch (request.do) {
      case "sh": {
        const { command, options } = request;

        const at = resolve(cwd, options.cwd ?? ".");
        const where = { project, work: cwd, policy, sources, folder: files };

        await checkCommand(command, { ...where, cwd: at, env: options.env });
        this.checkGoing();

        return this.commands.run(command, options, step);
      }

      default: {
        const { checkGoing } = this;
        const note = (text: string) => this.way.tell({ type: "log", step, text });
        const roots = [project, files];
        const work = onFiles(request, { cwd, roots, policy, sources, checkGoing, note });

        this.onDisk.add(work);

        try {
          return await work;
        } finally {
          this.onDisk.delete(work);
        }
      }
    }
  }

  private readonly checkGoing = (): void => {
    if (this.way.isOver()) {
      throw new Error("The run has ended.");
    }
  };
}
