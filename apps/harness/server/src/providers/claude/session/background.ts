import type { SDKMessage, SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import type { Update } from "../../../protocol";
import { OWN_BEGAN, ownEnded } from "../../own-turn";
import type { Sink } from "../../provider";

export const AGENT_TASKS = new Set([
  "local_agent",
  "remote_agent",
  "in_process_teammate",
  "local_workflow",
]);

const WAKE_WAIT_MS = 1_000;

export class Background {
  private live = 0;
  private runs = 0;
  private expectedWakes = 0;
  private woken = false;
  private working = false;
  private wakeWait: NodeJS.Timeout | undefined;

  constructor(
    private readonly sink: Sink,
    private readonly endOf: (result: SDKResultMessage) => Update,
  ) {}

  noticed(message: SDKMessage, inTurn: boolean): void {
    if (message.type === "result") {
      this.tellEnd(message, inTurn);
      this.rested();
    } else if (message.type === "system" && message.subtype === "init") {
      this.started(inTurn);
    } else if (message.type === "system" && message.subtype === "background_tasks_changed") {
      this.changed(
        message.tasks.filter(({ ambient, task_type }) => !ambient && AGENT_TASKS.has(task_type))
          .length,
      );
    }

    this.tell();
  }

  goOn(runs: number): void {
    this.runs = runs;
    this.tell();
  }

  stopped(): void {
    if (this.runs > 0) {
      this.working = false;
    }

    this.clear();
  }

  ended(): void {
    this.runs = 0;
    this.clear();
  }

  private started(inTurn: boolean): void {
    if (!inTurn) {
      const wasWoken = this.woken;

      this.woken = true;
      this.expectedWakes = Math.max(0, this.expectedWakes - 1);
      this.stopWaiting();
      this.tell();

      if (!wasWoken) {
        this.sink(OWN_BEGAN);
      }
    }
  }

  private tellEnd(result: SDKResultMessage, inTurn: boolean): void {
    if (this.woken && !inTurn) {
      this.sink(ownEnded(this.endOf(result)));
    }
  }

  private rested(): void {
    this.woken = false;

    if (this.live === 0 && this.expectedWakes > 0) {
      this.waitForWake();
    }
  }

  private changed(live: number): void {
    const hasEnded = this.live > 0 && live === 0;

    this.expectedWakes += Math.max(0, this.live - live);
    this.live = live;

    if (hasEnded) {
      this.waitForWake();
    } else if (live > 0) {
      this.stopWaiting();
    }
  }

  private waitForWake(): void {
    this.stopWaiting();

    this.wakeWait = setTimeout(() => {
      this.wakeWait = undefined;
      this.expectedWakes = 0;
      this.tell();
    }, WAKE_WAIT_MS);
  }

  private stopWaiting(): void {
    clearTimeout(this.wakeWait);
    this.wakeWait = undefined;
  }

  private clear(): void {
    this.live = 0;
    this.expectedWakes = 0;
    this.woken = false;
    this.stopWaiting();
    this.tell();
  }

  private tell(): void {
    const working = this.live > 0 || this.runs > 0 || this.woken || this.wakeWait !== undefined;

    if (working !== this.working) {
      this.working = working;
      this.sink({ event: "background", data: { working } });
    }
  }
}
