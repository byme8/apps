import { readImages } from "./images";
import { logError } from "./log";
import { Lookups } from "./lookup";
import {
  type Creating,
  type Opened,
  type Opening,
  type Resuming,
  type Sending,
  type Start,
  requireFolder,
} from "./opening";
import {
  type Answer,
  type Ask,
  type Called,
  type Harness,
  type OptionValue,
  RequestError,
  type ScenarioInfo,
  type SessionOption,
  type Update,
} from "./protocol";
import type { Manual, Message, Provider, Session, Sink } from "./providers/provider";

type Thread = { session?: Session; sending: Promise<void>; isClosing?: boolean };
type Send = (update: Update & { thread: number }) => void;
type Deliver = (session: Session, message: Message) => void | Promise<void>;

export class Sessions {
  private readonly threads = new Map<number, Thread>();
  private readonly closing = new Map<number, Promise<void>>();
  private readonly lookups: Lookups;

  constructor(
    private readonly providers: readonly Provider[],
    private readonly send: Send,
  ) {
    this.lookups = new Lookups(send);
  }

  harnesses(): Promise<Harness[]> {
    return Promise.all(
      this.providers.map(async (provider) => ({
        ...provider.definition,
        state: await provider.readiness(),
      })),
    );
  }

  create({ thread, harness, folder, symbols = false }: Creating): Promise<Opened> {
    const start: Start = (provider, sink, ask) => provider.create({ folder, symbols, sink, ask });

    return this.open({ thread, harness, folder, start });
  }

  resume(resuming: Resuming): Promise<Opened> {
    const { thread, harness, folder, fork = false, symbols = false, ...known } = resuming;

    const start: Start = (provider, sink, ask) =>
      provider[fork ? "fork" : "resume"]({ folder, symbols, sink, ask }, known);

    return this.open({ thread, harness, folder, start });
  }

  prompt(sending: Sending): Promise<void> {
    return this.deliver(sending, (session, message) => session.prompt(message));
  }

  found(thread: number, lookup: number, text: string): void {
    this.lookups.found(thread, lookup, text);
  }

  called(thread: number, call: number, answer: Called): void {
    this.lookups.called(thread, call, answer);
  }

  steer(sending: Sending): Promise<void> {
    return this.deliver(sending, (session, message) => session.steer(message));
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

  async interrupt(thread: number): Promise<void> {
    const session = this.session(thread);

    await this.threads.get(thread)?.sending;
    await session.interrupt();
  }

  session(thread: number): Session {
    const session = this.threads.get(thread)?.session;

    if (!session) {
      throw new RequestError("unknownThread", "The thread has no session.");
    }

    return session;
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
    const entry = this.threads.get(thread);

    this.threads.delete(thread);

    if (entry?.session) {
      entry.isClosing = true;
    }

    this.lookups.drop(thread);
    await this.end(thread, entry?.session);

    if (entry) {
      entry.isClosing = false;
    }
  }

  async closeAll(): Promise<void> {
    [...this.threads.keys()].forEach((thread) => void this.close(thread));

    await Promise.all(this.closing.values());
  }

  private end(thread: number, session: Session | undefined): Promise<void> {
    const earlier = this.closing.get(thread);

    const closed = Promise.allSettled([session?.close(), earlier]).then(([result]) => {
      if (result.status === "rejected") {
        logError("closing a session", result.reason);
      }

      if (this.closing.get(thread) === closed) {
        this.closing.delete(thread);
      }
    });

    this.closing.set(thread, closed);

    return closed;
  }

  private async open({ thread, harness, folder, start }: Opening): Promise<Opened> {
    const provider = this.provider(harness);
    const replaced = this.threads.get(thread);
    const entry: Thread = { sending: Promise.resolve() };

    this.threads.set(thread, entry);

    try {
      this.lookups.drop(thread);
      await this.end(thread, replaced?.session);
      await requireFolder(folder);

      const session = await start(provider, this.sink(thread, entry), this.asking(thread, entry));

      await this.keep(thread, entry, session);

      const { id, mark, read } = session;

      return { session: id, options: session.options(), mark, read };
    } catch (error) {
      if (this.isCurrent(thread, entry)) {
        this.threads.delete(thread);
      }

      throw error;
    }
  }

  private deliver(sending: Sending, hand: Deliver): Promise<void> {
    const { thread, message: id, uuid, text, images, context } = sending;
    const session = this.session(thread);
    const entry = this.threads.get(thread);

    const sent = (entry?.sending ?? Promise.resolve()).then(async () => {
      await hand(session, { id, uuid, text, context, images: await readImages(images) });
    });

    if (entry) {
      entry.sending = sent.catch(() => undefined);
    }

    return sent;
  }

  private provider(harness: string): Provider {
    const provider = this.providers.find(({ definition }) => definition.id === harness);

    if (!provider) {
      throw new RequestError("badRequest", "The harness is not known.");
    }

    return provider;
  }

  private isCurrent(thread: number, entry: Thread): boolean {
    return this.threads.get(thread) === entry;
  }

  private sink(thread: number, entry: Thread): Sink {
    return (update) => {
      if (entry.isClosing || this.isCurrent(thread, entry)) {
        this.send({ ...update, thread });
      }
    };
  }

  private asking(thread: number, entry: Thread): Ask {
    return this.lookups.asker(thread, () => this.isCurrent(thread, entry));
  }

  private async keep(thread: number, entry: Thread, session: Session): Promise<void> {
    if (!this.isCurrent(thread, entry)) {
      await session.close();

      throw new RequestError("unknownThread", "The thread was closed while its session started.");
    }

    entry.session = session;
  }
}
