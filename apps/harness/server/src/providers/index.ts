import { claudeProvider } from "./claude";
import { codexProvider } from "./codex";
import { fakeProvider } from "./fake";
import { secondWay } from "./fake/environment";
import { Library } from "./fake/library";
import { FIRST, SECOND } from "./fake/persona";
import { keepRuns } from "../workers/keeping";
import type { RunSettings } from "../workers/types";
import type { Provider } from "./provider";

const FAKE_FLAG = "--fake";
const CONSOLE_FLAG = "--console";
const SCENARIOS_FLAG = "--scenarios";
const SESSIONS_FLAG = "--sessions";
const RUNS_FLAG = "--runs";
const RUN_WAIT_FLAG = "--run-wait";

function valueOf(args: readonly string[], flag: string): string | undefined {
  const at = args.indexOf(flag);

  return at < 0 ? undefined : args[at + 1];
}

function runsOf(args: readonly string[], folder: string | undefined): RunSettings | undefined {
  if (folder === undefined) {
    return undefined;
  }

  const wait = Number(valueOf(args, RUN_WAIT_FLAG));

  return { folder, ...(wait > 0 ? { waitMs: wait } : {}) };
}

export function providersFor(args: readonly string[]): readonly Provider[] {
  const runs = valueOf(args, RUNS_FLAG);

  if (runs !== undefined) {
    void keepRuns(runs);
  }

  if (!args.includes(FAKE_FLAG)) {
    const settings = runsOf(args, runs);

    return [claudeProvider(settings), codexProvider(settings)];
  }

  const library = new Library(valueOf(args, SCENARIOS_FLAG));

  const settings = {
    sessions: valueOf(args, SESSIONS_FLAG),
    hasConsole: args.includes(CONSOLE_FLAG),
  };

  const personas = secondWay() === "none" ? [FIRST] : [FIRST, SECOND];

  return personas.map((persona) => fakeProvider(settings, persona, library));
}
