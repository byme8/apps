import { setImmediate as nextTick } from "node:timers/promises";

import { logError } from "../../../log";
import type { Order } from "../message";
import type { Ending, Step } from "../script/step";
import { Pace } from "./pace";
import type { Player } from "./player";
import type { Work } from "./work";

function broken(error: unknown): Ending {
  const message = error instanceof Error ? error.message : "The scenario is broken.";

  return { event: "failed", data: { kind: "agent", message, detail: "", sessionEnded: false } };
}

export class Playing {
  readonly name: string;
  readonly pace: Pace;
  private readonly steps: Step[];
  private readonly stop = new AbortController();

  constructor(order: Order, owner: AbortSignal, changed: () => void) {
    const { signal } = this.stop;

    this.name = order.scenario.name;
    this.steps = order.scenario.steps;
    this.pace = new Pace(order, { signal, owner, changed });
    owner.addEventListener("abort", () => this.stop.abort(), { once: true });
  }

  async endingOf(player: Player): Promise<Ending | undefined> {
    try {
      return await player.perform(this.steps);
    } catch (error) {
      if (this.pace.isStopped) {
        return undefined;
      }

      logError("a scenario", error);

      return broken(error);
    }
  }

  async leaveTo(work: Work): Promise<void> {
    this.pace.finish();
    work.withdrawAll(this.stop.signal);
    await nextTick();
    work.leaveAll(this.stop.signal);
    this.stop.abort();
  }
}
