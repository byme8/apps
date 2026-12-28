import type { Batch, Change, ConsoleChange, ConsoleState, LogEntry } from "../../src/link/types";
import { KINDS } from "./console/kinds";
import { SAVED, SCENARIOS } from "./console/scenarios";
import * as states from "./console/states";

const { numbered, STARTED, HEARD, entry } = states;
const HEARD_LOG = numbered([STARTED, HEARD]);

export function consoleBatch(number: number, ...inside: ConsoleChange[]): Batch {
  const changes = inside.map((change): Change => ({ kind: "console", change }));

  return { number, whole: false, changes };
}

function whole(state: ConsoleState, entries: LogEntry[], ...more: ConsoleChange[]): Batch {
  const { changes } = consoleBatch(
    1,
    { kind: "kinds", kinds: KINDS },
    { kind: "scenarios", list: SCENARIOS },
    { kind: "state", state },
    { kind: "log", thread: state.thread, entries },
    ...more,
  );

  return {
    number: 1,
    whole: true,
    changes: [{ kind: "appearance", appearance: "light" }, ...changes],
  };
}

export const CONSOLE_BATCHES: Record<string, Batch> = {
  usual: whole(states.TURN, HEARD_LOG),
  nothing: whole(states.NO_THREAD, []),
  start: whole(states.START, numbered([STARTED])),
  closed: whole(states.CLOSED, []),
  playing: whole(states.PLAYS, numbered([STARTED, entry("You played plan.")])),
  paused: whole(states.PAUSED, numbered([STARTED, entry("You played plan.")])),
  running: whole(states.SEARCHING, HEARD_LOG),
  asked: whole(states.ASKED, HEARD_LOG),
  answered: whole(states.ANSWERED, states.TALKED),
  ended: whole(states.ENDED, numbered([STARTED, HEARD, entry("Turn ended.")])),
  crashed: whole(states.CRASH, numbered([STARTED, HEARD, entry("The session has crashed.")])),
  refused: whole(states.REFUSED, HEARD_LOG),
  saved: whole(states.ACTED, HEARD_LOG, { kind: "scenarios", list: SAVED }),
  used: whole(states.TURN, HEARD_LOG, { kind: "used", form: 1, problem: "Fill in it first." }),
};
