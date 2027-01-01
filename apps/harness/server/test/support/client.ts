import { WebSocket } from "ws";

import type { ErrorCode, Update } from "../../src/protocol";

const WAIT_LIMIT_MS = 10_000;

export type Heard = Update & { thread: number };
export type Reply = { id: number; result?: unknown; error?: { code: ErrorCode; message: string } };

export class Refused extends Error {
  constructor(
    readonly code: ErrorCode,
    message: string,
  ) {
    super(message);
  }
}

type DataOf<Event extends Update["event"]> = Extract<Update, { event: Event }>["data"];

export function dataOf<Event extends Update["event"]>(heard: Heard, event: Event): DataOf<Event> {
  if (heard.event !== event) {
    throw new Error(`Expected ${event}, got ${heard.event}.`);
  }

  return heard.data as DataOf<Event>;
}

export function attempt(port: number, headers: Record<string, string>): Promise<number> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(`ws://127.0.0.1:${port}/`, { headers });

    socket.on("unexpected-response", (_, response) => {
      resolve(response.statusCode ?? 0);
      socket.terminate();
    });

    socket.on("open", () => {
      resolve(101);
      socket.terminate();
    });

    socket.on("error", (error) => {
      if (!error.message.startsWith("Unexpected server response")) {
        reject(error);
      }
    });
  });
}

export class Client {
  readonly events: Heard[] = [];
  onEvent: (heard: Heard) => void = () => undefined;
  private readonly replies = new Map<number, (reply: Reply) => void>();
  private readonly cursors = new Map<number, number>();
  private readonly waiting = new Set<() => void>();
  private last = 0;

  private constructor(private readonly socket: WebSocket) {
    socket.on("message", (data) => this.received(data.toString()));
  }

  static connect(port: number, token: string): Promise<Client> {
    const headers = { authorization: `Bearer ${token}` };
    const socket = new WebSocket(`ws://127.0.0.1:${port}/`, { headers });

    return new Promise((resolve, reject) => {
      socket.once("open", () => resolve(new Client(socket)));
      socket.once("error", reject);
    });
  }

  close(): void {
    this.socket.terminate();
  }

  send(method: string, params: object): Promise<Reply> {
    this.last += 1;

    const id = this.last;
    const reply = new Promise<Reply>((resolve) => this.replies.set(id, resolve));

    this.socket.send(JSON.stringify({ id, method, params }));

    return reply;
  }

  sendRaw(frame: string): void {
    this.socket.send(frame);
  }

  async call(method: string, params: object): Promise<unknown> {
    const { result, error } = await this.send(method, params);

    if (error) {
      throw new Refused(error.code, error.message);
    }

    return result;
  }

  eventsOf(thread: number): Heard[] {
    return this.events.filter((heard) => heard.thread === thread);
  }

  afterEnd(thread: number): string[] {
    const own = this.eventsOf(thread).map(({ event }) => event);

    return own.slice(own.lastIndexOf("turnEnded") + 1);
  }

  next(thread: number, event: Update["event"]): Promise<Heard> {
    return this.until(() => this.take(thread, event), `${event} of thread ${thread}`);
  }

  idle(thread: number): Promise<Heard> {
    return this.next(thread, "turnEnded");
  }

  private take(thread: number, event: Update["event"]): Heard | undefined {
    const from = this.cursors.get(thread) ?? 0;
    const own = this.eventsOf(thread);
    const at = own.findIndex((heard, index) => index >= from && heard.event === event);

    if (at < 0) {
      return undefined;
    }

    this.cursors.set(thread, at + 1);

    return own[at];
  }

  private until<Found>(look: () => Found | undefined, what: string): Promise<Found> {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`Nothing heard: ${what}.`)), WAIT_LIMIT_MS);

      const check = () => {
        const found = look();

        if (found === undefined) {
          return;
        }

        clearTimeout(timer);
        this.waiting.delete(check);
        resolve(found);
      };

      this.waiting.add(check);
      check();
    });
  }

  private received(frame: string): void {
    const message = JSON.parse(frame) as Reply | Heard;

    if ("id" in message) {
      this.replies.get(message.id)?.(message);
      this.replies.delete(message.id);

      return;
    }

    this.events.push(message);
    this.onEvent(message);

    for (const check of [...this.waiting]) {
      check();
    }
  }
}
