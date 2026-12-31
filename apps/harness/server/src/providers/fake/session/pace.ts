import { setImmediate as nextTick, setTimeout as sleep } from "node:timers/promises";

import type { Speed } from "../../../protocol";
import type { Timing } from "../message";

const FACTORS: Record<Speed, number> = { slow: 4, real: 1, fast: 0 };
const WORDS_IN_PART = 3;

export type Life = { signal: AbortSignal; owner: AbortSignal; changed?: () => void };

export class Pace {
  readonly signal: AbortSignal;
  readonly owner: AbortSignal;
  readonly answer: boolean | undefined;
  private readonly factor: number;
  private readonly changed: (() => void) | undefined;
  private hold: number | undefined;
  private waiting: (() => void)[] = [];
  private stepsTaken = 0;
  private isOver = false;

  constructor(
    private readonly timing: Timing,
    { signal, owner, changed }: Life,
  ) {
    const { speed, hold, answer } = timing;

    this.factor = FACTORS[speed];
    this.hold = hold;
    this.answer = answer;
    this.signal = signal;
    this.owner = owner;
    this.changed = changed;
  }

  outliving(owner: AbortSignal): Pace {
    return new Pace({ ...this.timing, hold: undefined }, { signal: owner, owner });
  }

  get isHeld(): boolean {
    return this.waiting.length > 0;
  }

  get isStopped(): boolean {
    return this.isOver || this.signal.aborted;
  }

  async step(): Promise<void> {
    this.signal.throwIfAborted();

    while (this.hold !== undefined && this.stepsTaken >= this.hold) {
      await this.untilReleased();
    }

    if (this.isOver) {
      throw new Error("The scenario was stopped.");
    }

    this.stepsTaken += 1;
  }

  stepOnce(): void {
    this.hold = this.stepsTaken + 1;
    this.release();
  }

  goOn(): void {
    this.hold = undefined;
    this.release();
  }

  finish(): void {
    this.isOver = true;
    this.goOn();
  }

  async pause(ms: number): Promise<void> {
    const wait = ms * this.factor;

    if (wait > 0) {
      await sleep(wait, undefined, { signal: this.signal });
    } else {
      await nextTick();
    }

    this.signal.throwIfAborted();
  }

  partsOf(text: string): string[] {
    if (this.factor === 0) {
      return [text];
    }

    const words = text.match(/\S+\s*|\s+/g) ?? [];
    const parts: string[] = [];

    for (let at = 0; at < words.length; at += WORDS_IN_PART) {
      parts.push(words.slice(at, at + WORDS_IN_PART).join(""));
    }

    return parts;
  }

  private release(): void {
    const released = this.waiting;

    this.waiting = [];

    for (const release of released) {
      release();
    }

    this.changed?.();
  }

  private untilReleased(): Promise<void> {
    return new Promise((resolve, reject) => {
      const stop = () => reject(this.signal.reason);

      this.signal.addEventListener("abort", stop, { once: true });

      this.waiting.push(() => {
        this.signal.removeEventListener("abort", stop);
        resolve();
      });

      this.changed?.();
    });
  }
}
