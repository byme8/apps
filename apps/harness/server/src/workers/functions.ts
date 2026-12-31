import { AsyncLocalStorage } from "node:async_hooks";
import * as path from "node:path";

import { closed } from "./closed";
import { fileFunctions } from "./files/functions";
import { lineIn } from "./script";
import { Refused } from "./laws/shell";
import type { Failure, Happening, Outcome, Request, ShellOptions } from "./types";

export interface Channel {
  tell: (event: Happening) => void;
  ask: (step: number, request: Request) => Promise<unknown>;
}

export interface Place {
  cwd: string;
  files: string;
  lines?: number[];
}

type Here = () => number;

export class CommandFailed extends Error {
  override name = "CommandFailed";

  constructor(
    readonly outcome: Outcome,
    text: string,
    readonly line?: number,
  ) {
    const how = outcome.broken ? ` ${outcome.broken}` : `, exit ${outcome.code}`;

    super(`command ${outcome.command}${how}: ${text}`);
  }

  get stdout(): string {
    return this.outcome.stdout;
  }

  get stderr(): string {
    return this.outcome.stderr;
  }
}

export function show(value: unknown): string {
  if (typeof value === "string") {
    return value;
  }

  if (value instanceof Error) {
    return `${value.name}: ${value.message}`;
  }

  try {
    return JSON.stringify(value, null, 2) ?? String(value);
  } catch {
    return String(value);
  }
}

function numberOf(value: unknown): number {
  const number = typeof value === "symbol" ? NaN : Number(value);

  return Number.isFinite(number) ? number : 0;
}

export function failed({ message, refused }: Failure): Error {
  return refused ? new Refused(message) : new Error(message);
}

function answered({ code, stdout, stderr }: Outcome) {
  const text = stdout.trim();

  return {
    code,
    stdout,
    stderr,
    text,
    lines: text ? text.split("\n") : [],
    json: () => JSON.parse(stdout) as unknown,
  };
}

function shell({ ask }: Channel, here: Here, lines: number[] | undefined) {
  return async function sh(command: string, given?: ShellOptions | null): Promise<unknown> {
    const options = given ?? {};
    const line = lineIn(new Error().stack, lines);
    const request: Request = { do: "sh", command: String(command), options };
    const outcome = (await ask(here(), request)) as Outcome;

    if (outcome.broken || (outcome.code !== 0 && !options.allowFail)) {
      throw new CommandFailed(outcome, request.command, line);
    }

    return answered(outcome);
  };
}

function stepping({ tell }: Channel, inside: AsyncLocalStorage<number>, here: Here) {
  let steps = 0;

  return async function step(name: string, body: () => unknown): Promise<unknown> {
    const id = ++steps;
    const began = performance.now();

    const end = (ok: boolean, error?: string) => {
      const ms = Math.round(performance.now() - began);

      tell({ type: "step.end", step: id, ok, ms, ...(error === undefined ? {} : { error }) });
    };

    tell({ type: "step.start", step: id, parent: here(), name: String(name) });

    try {
      const value = await inside.run(id, async () => body());

      end(true);

      return value;
    } catch (error) {
      end(false, show(error instanceof Error ? error.message : error).split("\n")[0]);
      throw error;
    }
  };
}

function telling({ tell }: Channel, here: Here) {
  const log = (...values: unknown[]) =>
    tell({ type: "log", step: here(), text: values.map(show).join(" ") });

  const progress = (done: unknown, total: unknown, label?: unknown) =>
    tell({
      type: "progress",
      step: here(),
      done: numberOf(done),
      total: numberOf(total),
      ...(label === undefined || label === null ? {} : { label: show(label) }),
    });

  return { log, progress };
}

export function functionsOf(channel: Channel, place: Place): Record<string, unknown> {
  const inside = new AsyncLocalStorage<number>();
  const here = () => inside.getStore() ?? 0;
  const step = stepping(channel, inside, here);
  const sh = shell(channel, here, place.lines);
  const { log, progress } = telling(channel, here);

  return {
    step,
    progress,
    log,
    sh,
    ...fileFunctions((request) => channel.ask(here(), request), place.cwd),
    remove: async (file: string) => {
      await channel.ask(here(), { do: "remove", file });

      const target = path.resolve(place.cwd, file).replaceAll("'", `'\\''`);

      await sh(`rm -rf '${target}'`);
    },
    path,
    dir: place.files,
    console: { log, info: log, warn: log, error: log, debug: log },
    process: closed("process", {
      env: { ...process.env },
      cwd: () => place.cwd,
      platform: process.platform,
    }),
  };
}
