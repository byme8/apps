import { stat } from "node:fs/promises";

import { logError } from "./log";
import {
  type Answer,
  type Harness,
  type OptionValue,
  RequestError,
  type ScenarioInfo,
  type SessionOption,
  type Update,
} from "./protocol";
import type { Manual, Provider, Session, Sink } from "./providers/provider";

type Thread = { session?: Session };
type Created = { session: string; options: SessionOption[] };
type Send = (update: Update & { thread: number }) => void;

async function requireFolder(path: string): Promise<void> {
  const found = await stat(path).catch(() => undefined);

  if (!found?.isDirectory()) {
    throw new RequestError("folder", `${path} is not a folder.`);
  }
}

export class Sessions {
  private readonly threads = new Map<number, Thread>();

  constructor(
    private readonly providers: readonly Provider[],
    private readonly send: Send,
  ) {}

  harnesses(): Promise<Harness[]> {
    return Promise.all(
      this.providers.map(async (provider) => ({
        ...provider.definition,
        state: await provider.readiness(),
      })),
    );
  }

  async create(thread: number, harness: string, folder: string): Promise<Created> {
    const provider = this.provider(harness);

    await requireFolder(folder);

    const replaced = this.threads.get(thread);
    const entry: Thread = {};

    this.threads.set(thread, entry);
    await replaced?.session?.close();

    try {
      const session = await provider.create(folder, this.sink(thread, entry));

      await this.keep(thread, entry, session);

      return { session: session.id, options: session.options() };
    } catch (error) {
      if (this.isCurrent(thread, entry)) {
        this.threads.delete(thread);
      }

      throw error;
    }
  }

  prompt(thread: number, text: string): void {
    this.session(thread).prompt(text);
  }

  answer(thread: number, request: number, choice: string): void {
    this.session(thread).answer(request, choice);
  }

  reply(thread: number, request: number, answers: Answer[] | null): void {
    this.session(thread).reply(request, answers);
  }

  async setOption(
    thread: number,
    option: string,
    value: OptionValue,
  ): Promise<{ options: SessionOption[] }> {
    return { options: await this.session(thread).setOption(option, value) };
  }

  interrupt(thread: number): Promise<void> {
    return this.session(thread).interrupt();
  }

  manual(thread: number): Manual {
    const { manual } = this.session(thread);

    if (!manual) {
      throw new RequestError("badRequest", "This agent cannot be played by hand.");
    }

    return manual;
  }

  scenarios(): ScenarioInfo[] {
    const lists = this.providers.flatMap(({ scenarios }) => (scenarios ? [scenarios()] : []));

    if (lists.length === 0) {
      throw new RequestError("badRequest", "This agent has no scenarios.");
    }

    return lists.flat();
  }

  async close(thread: number): Promise<void> {
    const session = this.threads.get(thread)?.session;

    this.threads.delete(thread);
    await session?.close();
  }

  async closeAll(): Promise<void> {
    const threads = [...this.threads.values()];

    this.threads.clear();

    const closed = await Promise.allSettled(threads.map(({ session }) => session?.close()));

    for (const result of closed) {
      if (result.status === "rejected") {
        logError("closing a session", result.reason);
      }
    }
  }

  private provider(harness: string): Provider {
    const provider = this.providers.find(({ definition }) => definition.id === harness);

    if (!provider) {
      throw new RequestError("badRequest", "The harness is not known.");
    }

    return provider;
  }

  private session(thread: number): Session {
    const session = this.threads.get(thread)?.session;

    if (!session) {
      throw new RequestError("unknownThread", "The thread has no session.");
    }

    return session;
  }

  private isCurrent(thread: number, entry: Thread): boolean {
    return this.threads.get(thread) === entry;
  }

  private sink(thread: number, entry: Thread): Sink {
    return (update) => {
      if (this.isCurrent(thread, entry)) {
        this.send({ ...update, thread });
      }
    };
  }

  private async keep(thread: number, entry: Thread, session: Session): Promise<void> {
    if (!this.isCurrent(thread, entry)) {
      await session.close();

      throw new RequestError("unknownThread", "The thread was closed while its session started.");
    }

    entry.session = session;
  }
}
