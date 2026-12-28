import type { Speed } from "../../../protocol";
import type { Ending, Step } from "../script/step";

export const DONE: Ending = { event: "turnEnded", data: { reason: "endTurn" } };

const CANCELLED: Ending = { event: "turnEnded", data: { reason: "cancelled" } };

export class Turn {
  readonly ended: Promise<Ending>;
  readonly later: Step[] = [];
  speed: Speed = "real";
  done: Promise<void> = Promise.resolve();
  private readonly stop = new AbortController();
  private settle: (ending: Ending) => void = () => undefined;

  constructor() {
    this.ended = new Promise((resolve) => {
      this.settle = resolve;
    });
  }

  get signal(): AbortSignal {
    return this.stop.signal;
  }

  end(ending: Ending): void {
    this.settle(ending);
  }

  cancel(): void {
    this.settle(CANCELLED);
    this.stop.abort();
  }

  close(): void {
    this.stop.abort();
  }
}
