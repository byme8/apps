import { RequestError } from "./protocol";
import type { Limits, Provider } from "./providers/provider";
import { aborted } from "./small";

const LIMIT_MS = 25_000;
const TOO_LATE = "The agent did not tell its limits in time.";
const STOPPED = "The check was stopped.";

type Told = { limits: Limits };
type Running = { stop: AbortController; done: Promise<unknown>; told: Promise<Told> };

export class LimitChecks {
  private readonly running = new Map<string, Running>();
  private hasStopped = false;

  constructor(private readonly providers: readonly Provider[]) {}

  check(harness: string): Promise<Told> {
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

  private start(harness: string): Running {
    const provider = this.providers.find(({ definition }) => definition.id === harness);

    if (!provider) {
      throw new RequestError("badRequest", "The harness is not known.");
    }

    const stop = new AbortController();
    const answered = provider.limits(stop.signal);
    const done = answered.catch(() => undefined);
    const running = { stop, done, told: this.told(harness, stop, answered) };

    this.running.set(harness, running);

    return running;
  }

  private async told(harness: string, stop: AbortController, answered: Promise<Limits>) {
    const late = new RequestError("timeOut", TOO_LATE);
    const timer = setTimeout(() => stop.abort(late), LIMIT_MS);

    try {
      return { limits: await Promise.race([answered, aborted(stop.signal)]) };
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
