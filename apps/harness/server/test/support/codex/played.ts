import { type Server, type Socket, createServer } from "node:net";

import { type Answer, CODEX_THREAD, type Tell, USUAL } from "./answers";
import type { Order, Told } from "./relay";
import { Waiter } from "./waiter";

export type Frame = {
  id?: number | string;
  method?: string;
  params?: Record<string, unknown>;
  result?: Record<string, unknown>;
  error?: { code: number; message: string };
};

const OPENINGS = new Set(["thread/start", "thread/resume", "thread/fork"]);

export class PlayedCodex {
  readonly heard: Frame[] = [];
  readonly pids: number[] = [];
  readonly args: string[][] = [];
  readonly answers: Record<string, Answer> = { ...USUAL };
  closed = 0;
  turns = 0;
  private readonly waiter = new Waiter();
  private readonly server: Server;
  private readonly living = new Set<Socket>();
  private latest: Socket | undefined;
  private asked = 0;

  constructor() {
    this.answers["turn/start"] = () => {
      this.turns += 1;

      return { turn: { id: this.turn } };
    };

    this.answers["turn/interrupt"] = () => {
      this.endTurn("interrupted");

      return {};
    };

    this.server = createServer((socket) => this.joined(socket));
  }

  get turn(): string {
    return `turn-${this.turns}`;
  }

  get running(): number {
    return this.living.size;
  }

  listen(path: string): Promise<void> {
    return new Promise((resolve) => {
      this.server.listen(path, resolve);
    });
  }

  close(): void {
    this.waiter.end();
    this.living.forEach((socket) => socket.destroy());
    this.server.close();
  }

  order(order: Order): void {
    this.latest?.write(`${JSON.stringify(order)}\n`);
  }

  send(frame: object): void {
    this.order({ line: JSON.stringify(frame) });
  }

  tell(method: string, params: object = {}): void {
    this.send({ method, params: { threadId: CODEX_THREAD, ...params } });
  }

  item(item: object, isDone = true): void {
    this.tell(isDone ? "item/completed" : "item/started", { item });
  }

  endTurn(status: "completed" | "interrupted" | "failed" = "completed", error?: object): void {
    this.tell("turn/completed", { turn: { id: this.turn, status, ...(error ? { error } : {}) } });
  }

  ask(method: string, params: object = {}): { id: string; reply: Promise<Frame> } {
    this.asked += 1;

    const id = `asked-${this.asked}`;

    this.send({ id, method, params: { threadId: CODEX_THREAD, ...params } });

    return { id, reply: this.until(`a reply to ${method}`, () => this.replyTo(id)) };
  }

  replyTo(id: string): Frame | undefined {
    return this.heard.find((frame) => frame.id === id && frame.method === undefined);
  }

  async settled(): Promise<void> {
    await this.ask("test/is-everything-read").reply;
  }

  requests(method: string): Record<string, unknown>[] {
    return this.heard.filter((frame) => frame.method === method).map(({ params }) => params ?? {});
  }

  request(method: string, at = 0): Promise<Record<string, unknown>> {
    return this.until(`${method} number ${at + 1}`, () => this.requests(method)[at]);
  }

  until<Found>(what: string, look: () => Found | undefined): Promise<Found> {
    return this.waiter.until(what, look);
  }

  private joined(socket: Socket): void {
    let rest = "";

    if (!this.latest || !this.living.has(this.latest)) {
      this.latest = socket;
    }

    this.living.add(socket);
    socket.on("error", () => undefined);

    socket.on("close", () => {
      this.living.delete(socket);
      this.waiter.look();
    });

    socket.setEncoding("utf8").on("data", (text: string) => {
      const lines = (rest + text).split("\n");

      rest = lines.pop() ?? "";
      lines.forEach((line) => this.told(socket, JSON.parse(line) as Told));
      this.waiter.look();
    });
  }

  private told(socket: Socket, told: Told): void {
    if ("pid" in told) {
      this.pids.push(told.pid);
      this.args.push(told.args);
    } else if ("closed" in told) {
      this.closed += 1;
    } else {
      this.took(socket, JSON.parse(told.line) as Frame);
    }
  }

  private took(socket: Socket, frame: Frame): void {
    this.heard.push(frame);

    const { id, method, params = {} } = frame;

    if (id === undefined || method === undefined) {
      return;
    }

    if (OPENINGS.has(method) && !params.ephemeral) {
      this.latest = socket;
    }

    const write = (told: object) => {
      socket.write(`${JSON.stringify({ line: JSON.stringify(told) })}\n`);
    };

    const tell: Tell = (about, told) => write({ method: about, params: told });

    void this.answerTo(method, params, tell).then((answer) => {
      if (answer) {
        write({ id, ...answer });
      }
    });
  }

  private async answerTo(method: string, params: Record<string, unknown>, tell: Tell) {
    const answer = this.answers[method];

    if (!answer) {
      return { error: { code: -32_601, message: `The stand-in does not know ${method}.` } };
    }

    try {
      const result = await answer(params, tell);

      return result === undefined ? undefined : { result };
    } catch (error) {
      return { error: { code: -32_000, message: (error as Error).message } };
    }
  }
}
