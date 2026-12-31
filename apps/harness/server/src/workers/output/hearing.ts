import type { Readable } from "node:stream";

import { Held, type OutputFile } from "./writing";

const QUIET_MS = 100;
const GRACE_MS = 1000;

interface Way {
  isWanted: () => boolean;
  heard: (part: string) => void;
  closed: () => void;
}

export class Hearing {
  readonly stdout = new Held();
  readonly stderr = new Held();
  private readonly open = new Set<Readable>();
  private readonly closed: Promise<void>;
  private close!: () => void;
  private isHolding = true;
  private isOver = false;
  private last = 0;

  constructor(
    private readonly log: OutputFile,
    streams: { stdout: Readable; stderr: Readable },
    private readonly way: Way,
  ) {
    this.closed = new Promise((done) => {
      this.close = done;
    });

    this.listen(streams.stdout, this.stdout);
    this.listen(streams.stderr, this.stderr);
  }

  async rest(isWaiting: () => boolean): Promise<void> {
    let timer: NodeJS.Timeout | undefined;
    let until = Date.now() + GRACE_MS;

    const quiet = new Promise<void>((done) => {
      const look = () => {
        const now = Date.now();

        if (isWaiting()) {
          until = now + GRACE_MS;
          timer = setTimeout(look, QUIET_MS);
        } else if (now >= until || now - this.last >= QUIET_MS) {
          done();
        } else {
          timer = setTimeout(look, QUIET_MS);
        }
      };

      timer = setTimeout(look, QUIET_MS);
    });

    await Promise.race([this.closed, quiet]);
    clearTimeout(timer);
    this.isHolding = false;
  }

  stop(): void {
    if (this.isOver) {
      return;
    }

    this.isOver = true;
    this.open.forEach((stream) => stream.destroy());
    this.log.close();
    this.close();
    this.way.closed();
  }

  private listen(stream: Readable, held: Held): void {
    const end = () => {
      this.open.delete(stream);

      if (!this.open.size) {
        this.stop();
      }
    };

    this.open.add(stream);
    stream.setEncoding("utf8");
    stream.on("data", (part: string) => this.take(part, held));
    stream.once("end", end).once("close", end).on("error", end);
  }

  private take(part: string, held: Held): void {
    if (this.isOver || !this.way.isWanted()) {
      return;
    }

    this.last = Date.now();
    this.log.write(part);

    if (this.isHolding) {
      held.add(part);
    }

    this.way.heard(part);
  }
}
