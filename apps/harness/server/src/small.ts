import { RequestError } from "./protocol";
import type { Provider, Question, Small } from "./providers/provider";

const LIMIT_MS = 120_000;
const TOO_LATE = "The small model did not answer in time.";
const STOPPED = "The request was stopped.";

export type Asking = Omit<Question, "signal"> & { thread: number; harness: string };

type Running = { stop: AbortController; done: Promise<unknown> };

export function aborted(signal: AbortSignal): Promise<never> {
  return new Promise((_, reject) => {
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  });
}

export class SmallRequests {
  private readonly running = new Map<number, Running>();

  constructor(private readonly providers: readonly Provider[]) {}

  async ask({ thread, harness, ...question }: Asking): Promise<{ answer: unknown }> {
    const small = this.small(harness);

    if (this.running.has(thread)) {
      throw new RequestError("badRequest", "A request for this thread is already running.");
    }

    const stop = new AbortController();
    const late = new RequestError("timeOut", TOO_LATE);
    const timer = setTimeout(() => stop.abort(late), LIMIT_MS);
    const answered = small.answer({ ...question, signal: stop.signal });
    const running = { stop, done: answered.catch(() => undefined) };

    this.running.set(thread, running);

    try {
      return { answer: await Promise.race([answered, aborted(stop.signal)]) };
    } catch (error) {
      throw stop.signal.aborted ? stop.signal.reason : error;
    } finally {
      clearTimeout(timer);

      if (this.running.get(thread) === running) {
        this.running.delete(thread);
      }
    }
  }

  stop(thread: number): void {
    this.running.get(thread)?.stop.abort(new RequestError("agent", STOPPED));
    this.running.delete(thread);
  }

  async stopAll(): Promise<void> {
    const stopped = [...this.running.values()];

    for (const thread of [...this.running.keys()]) {
      this.stop(thread);
    }

    await Promise.all(stopped.map(({ done }) => done));
  }

  private small(harness: string): Small {
    const provider = this.providers.find(({ definition }) => definition.id === harness);

    if (!provider?.small) {
      throw new RequestError("badRequest", "The harness has no small model.");
    }

    return provider.small;
  }
}
