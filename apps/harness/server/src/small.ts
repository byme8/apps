import { RequestError } from "./protocol";
import type { SmallPurpose } from "./calls";
import type { Provider, Question, Small } from "./providers/provider";

const LIMITS_MS: Record<SmallPurpose, number> = { topics: 120_000, sorting: 30_000 };
const TOO_LATE = "The small model did not answer in time.";
const STOPPED = "The request was stopped.";

export type Asking = Omit<Question, "signal"> & {
  thread: number;
  purpose: SmallPurpose;
  harness: string;
};

type Key = `${number} ${SmallPurpose}`;
type Running = { stop: AbortController; done: Promise<unknown> };

function keyOf(thread: number, purpose: SmallPurpose): Key {
  return `${thread} ${purpose}`;
}

export function aborted(signal: AbortSignal): Promise<never> {
  return new Promise((_, reject) => {
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  });
}

export class SmallRequests {
  private readonly running = new Map<Key, Running>();

  constructor(private readonly providers: readonly Provider[]) {}

  async ask({ thread, purpose, harness, ...question }: Asking): Promise<{ answer: unknown }> {
    const small = this.small(harness);
    const key = keyOf(thread, purpose);

    if (this.running.has(key)) {
      throw new RequestError("badRequest", "A request for this thread is already running.");
    }

    const stop = new AbortController();
    const late = new RequestError("timeOut", TOO_LATE);
    const timer = setTimeout(() => stop.abort(late), LIMITS_MS[purpose]);
    const answered = small.answer({ ...question, signal: stop.signal });
    const running = { stop, done: answered.catch(() => undefined) };

    this.running.set(key, running);

    try {
      return { answer: await Promise.race([answered, aborted(stop.signal)]) };
    } catch (error) {
      throw stop.signal.aborted ? stop.signal.reason : error;
    } finally {
      clearTimeout(timer);

      if (this.running.get(key) === running) {
        this.running.delete(key);
      }
    }
  }

  stop(thread: number, purpose: SmallPurpose): void {
    this.end(keyOf(thread, purpose));
  }

  async stopAll(): Promise<void> {
    const stopped = [...this.running.values()];

    for (const key of [...this.running.keys()]) {
      this.end(key);
    }

    await Promise.all(stopped.map(({ done }) => done));
  }

  private end(key: Key): void {
    this.running.get(key)?.stop.abort(new RequestError("agent", STOPPED));
    this.running.delete(key);
  }

  private small(harness: string): Small {
    const provider = this.providers.find(({ definition }) => definition.id === harness);

    if (!provider?.small) {
      throw new RequestError("badRequest", "The harness has no small model.");
    }

    return provider.small;
  }
}
