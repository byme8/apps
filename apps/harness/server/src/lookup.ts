import type { LookUp, Update } from "./protocol";

const ANSWER_LIMIT_MS = 10_000;
const TOO_LATE = "Harness did not answer in time.";

export const CLOSED = "The conversation was closed.";

type Send = (update: Update & { thread: number }) => void;

type Waiting = {
  thread: number;
  answer(text: string): void;
  fail(reason: string): void;
};

export class Lookups {
  private readonly waiting = new Map<number, Waiting>();
  private last = 0;

  constructor(private readonly send: Send) {}

  ask(thread: number, what: LookUp): Promise<string> {
    this.last += 1;

    const lookup = this.last;

    return new Promise((resolve, reject) => {
      const settle = () => {
        clearTimeout(timer);
        this.waiting.delete(lookup);
      };

      const fail = (reason: string) => {
        settle();
        reject(new Error(reason));
      };

      const answer = (text: string) => {
        settle();
        resolve(text);
      };

      const timer = setTimeout(() => fail(TOO_LATE), ANSWER_LIMIT_MS);

      this.waiting.set(lookup, { thread, answer, fail });
      this.send({ event: "lookUp", data: { lookup, what }, thread });
    });
  }

  found(thread: number, lookup: number, text: string): void {
    const waiting = this.waiting.get(lookup);

    if (waiting?.thread === thread) {
      waiting.answer(text);
    }
  }

  drop(thread: number): void {
    for (const waiting of [...this.waiting.values()]) {
      if (waiting.thread === thread) {
        waiting.fail(CLOSED);
      }
    }
  }
}
