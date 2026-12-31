import { Script } from "node:vm";

import { closedNames, FUNCTIONS } from "./names";
import { Refused } from "./laws/shell";
import { ScriptError, strip } from "./strip";
import type { Prepared } from "./types";

export const FILE = "worker.ts";
const SLOT = "__slot";

const LOADS =
  "[RULE-worker-sdk] a worker loads no modules; " +
  `its functions are globals: ${FUNCTIONS.join(", ")}`;

export type Slot = { run?: () => Promise<unknown> };
type Make = (slot: Slot, ...values: unknown[]) => void;

export function lineIn(stack: string | undefined, lines?: number[]): number | undefined {
  const found = /worker\.ts:(\d+)/.exec(stack ?? "");
  const line = found ? Number(found[1]) : undefined;

  return line === undefined || !lines ? line : lines[line - 1];
}

export function compile(code: string, names: string[]): Make {
  const made = new Script(
    `(class { static make(${[SLOT, ...names].join(", ")}) {${code}\n}}).make`,
    { filename: FILE },
  );

  return made.runInThisContext() as Make;
}

function located(script: string, problem: string, line?: number): ScriptError {
  if (line === undefined) {
    return new ScriptError(problem);
  }

  const text = script.split("\n")[line - 1];

  if (text === undefined) {
    return new ScriptError(`${problem}, at the end of the script`);
  }

  return new ScriptError(`line ${line}: ${problem}\n  ${text.trim()}`, line);
}

export async function prepare(script: string): Promise<Prepared> {
  const source = `${SLOT}.run = class { static async run() {${script}\n}}.run`;

  const stripped = await strip(source).catch((error: unknown) => {
    if (!(error instanceof ScriptError)) {
      throw error;
    }

    const text = script.split("\n")[(error.line ?? 0) - 1] ?? "";

    if (/^\s*import\b/.test(text)) {
      throw new Refused(LOADS);
    }

    throw located(script, error.problem, error.line);
  });

  try {
    compile(stripped.code, [...FUNCTIONS, ...closedNames()]);
  } catch (error) {
    const { message, stack } = error as Error;

    if (/\bimport\.meta\b|^export default require/m.test(stripped.code)) {
      throw new Refused(LOADS);
    }

    throw located(script, message, lineIn(stack, stripped.lines));
  }

  return { script, ...stripped };
}

export function refusedLoading(error: unknown): boolean {
  return (error as { code?: string }).code === "ERR_VM_DYNAMIC_IMPORT_CALLBACK_MISSING";
}

export const loadingRefusal = (): Refused => new Refused(LOADS);
