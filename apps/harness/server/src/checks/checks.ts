import { RequestError } from "../protocol";
import type { Provider } from "../providers/provider";
import { aborted } from "../small";

const LIMIT_MS = 25_000;
const STOPPED = "The check was stopped.";

type Asking<T> = {
  ask: (provider: Provider, signal: AbortSignal) => Promise<T>;
  tooLate: string;
};

type Running<T> = { stop: AbortController; done: Promise<unknown>; told: Promise<T> };

export class Checks<T> {
  private readonly running = new Map<string, Running<T>>();
  private hasStopped = false;

  constructor(
    private readonly providers: readonly Provider[],
    private readonly asking: Asking<T>,
  ) {}

  check(harness: string): Promise<T> {
    return (this.running.get(harness) ?? this.start(harness)).told;
  }

  async stopAll(): Promise<void> {
    this.hasStopped = true;

    const stopped = [...this.running.values()];

    for (const { stop } of stopped) {
      stop.abort(new RequestError("agent", STOPPED));
    }

    await Promise.all(stopped.map(({ done }) => done));
  }

  private start(harness: string): Running<T> {
    const provider = this.providers.find(({ definition }) => definition.id === harness);

    if (!provider) {
      throw new RequestError("badRequest", "The harness is not known.");
    }

    const stop = new AbortController();
    const answered = this.asking.ask(provider, stop.signal);
    const done = answered.catch(() => undefined);
    const running = { stop, done, told: this.told(harness, stop, answered) };

    this.running.set(harness, running);

    return running;
  }

  private async told(harness: string, stop: AbortController, answered: Promise<T>): Promise<T> {
    const late = new RequestError("timeOut", this.asking.tooLate);
    const timer = setTimeout(() => stop.abort(late), LIMIT_MS);

    try {
      return await Promise.race([answered, aborted(stop.signal)]);
    } catch (error) {
      if (this.hasStopped) {
        return await new Promise<never>(() => undefined);
      }

      throw stop.signal.aborted ? stop.signal.reason : error;
    } finally {
      clearTimeout(timer);
      this.running.delete(harness);
    }
  }
}
