import { closeCodeFromText, closed } from "./closed";
import { CommandFailed, failed, functionsOf, show } from "./functions";
import { closedNames } from "./names";
import { compile, lineIn, loadingRefusal, refusedLoading, type Slot } from "./script";
import { Refused } from "./laws/shell";
import type { Failure, FromWorker, Request, ToWorker } from "./types";

export const WORKER_FLAG = "--worker-process";

type Send = (message: FromWorker) => void;
type Start = Extract<ToWorker, { type: "start" }>;
type Answer = Exclude<ToWorker, Start>;

interface Waiting {
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}

export function isWorkerProcess(): boolean {
  return process.argv[2] === WORKER_FLAG && process.send !== undefined;
}

function failureOf(thrown: unknown, lines?: number[]): Failure {
  const error = refusedLoading(thrown) ? loadingRefusal() : thrown;
  const known = error instanceof CommandFailed ? error : undefined;
  const line = known?.line ?? lineIn((thrown as Error | undefined)?.stack, lines);

  return {
    message: show(error instanceof Error ? error.message : error),
    refused: error instanceof Refused,
    ...(known ? { command: known.outcome.command } : {}),
    ...(line === undefined ? {} : { line }),
  };
}

class Calls {
  private readonly waiting = new Map<number, Waiting>();
  private made = 0;

  constructor(private readonly send: Send) {}

  ask(step: number, request: Request): Promise<unknown> {
    return new Promise((resolve, reject) => {
      const call = ++this.made;

      this.waiting.set(call, { resolve, reject });
      this.send({ type: "call", call, step, request });
    });
  }

  settle(message: Answer): void {
    const asked = this.waiting.get(message.call);

    this.waiting.delete(message.call);

    if (message.type === "answer") {
      asked?.resolve(message.value);
    } else {
      asked?.reject(failed(message.failure));
    }
  }
}

async function run({ code, lines, cwd, files }: Start, send: Send, calls: Calls): Promise<void> {
  const place = { cwd, files, ...(lines ? { lines } : {}) };

  const functions = functionsOf(
    {
      tell: (event) => send({ type: "event", event }),
      ask: (step, request) => calls.ask(step, request),
    },
    place,
  );

  const names = closedNames();
  const make = compile(code, [...Object.keys(functions), ...names]);
  const slot: Slot = {};
  const fail = (error: unknown) => send({ type: "failed", failure: failureOf(error, lines) });

  process.on("unhandledRejection", fail);
  process.on("uncaughtException", fail);
  closeCodeFromText();

  try {
    make(slot, ...Object.values(functions), ...names.map((name) => closed(name)));

    const value = await slot.run?.();

    send({ type: "done", ...(value === undefined ? {} : { result: show(value) }) });
  } catch (error) {
    fail(error);
  }
}

export function workerProcess(): void {
  const send = process.send?.bind(process) as Send;
  const calls = new Calls(send);

  process.on("disconnect", () => process.exit(0));

  process.on("message", (message: ToWorker) => {
    if (message.type === "start") {
      void run(message, send, calls);
    } else {
      calls.settle(message);
    }
  });

  send({ type: "ready" });
}
