import { create } from "zustand";

import { carrier } from "./carrier";
import type {
  Appearance,
  Batch,
  Change,
  ConsoleChange,
  ConsoleState,
  DeviceQuestion,
  Intent,
  KindForm,
  LogEntry,
  ScenarioRow,
  Settings,
} from "./types";

export type Used = { form: number; problem: string | null };

export type ConsoleSeen = {
  kinds: KindForm[];
  scenarios: ScenarioRow[];
  state: ConsoleState | null;
  log: LogEntry[];
  used: Used[];
};

export type Further = {
  number: number;
  isWaiting: boolean;
  appearance: Appearance;
  device: DeviceQuestion | null;
  settings: Settings | null;
  console: ConsoleSeen;
};

const MOST_LINES = 200;

export const NOTHING_FURTHER: Further = {
  number: 0,
  isWaiting: true,
  appearance: "system",
  device: null,
  settings: null,
  console: { kinds: [], scenarios: [], state: null, log: [], used: [] },
};

function inConsole(seen: ConsoleSeen, what: ConsoleChange): ConsoleSeen {
  switch (what.kind) {
    case "kinds":
      return { ...seen, kinds: what.kinds };
    case "scenarios":
      return { ...seen, scenarios: what.list };
    case "state":
      return { ...seen, state: what.state };
    case "log":
      return { ...seen, log: what.entries };
    case "logged":
      return { ...seen, log: [...seen.log, ...what.entries].slice(-MOST_LINES) };
    case "used":
      return { ...seen, used: [...seen.used, { form: what.form, problem: what.problem }] };
  }
}

function changed(seen: Further, what: Change): Further {
  switch (what.kind) {
    case "appearance":
      return { ...seen, appearance: what.appearance };
    case "device":
      return { ...seen, device: what.question };
    case "settings":
      return { ...seen, settings: what.settings };
    case "console":
      return { ...seen, console: inConsole(seen.console, what.change) };
    default:
      return seen;
  }
}

export function furtherApplied(seen: Further, { number, changes }: Batch): Further {
  const start = { ...seen, number, isWaiting: false, console: { ...seen.console, used: [] } };

  return changes.reduce(changed, start);
}

export const useFurther = create<Further>()(() => NOTHING_FURTHER);

export function intendFurther(intent: Intent): void {
  carrier.intend(intent);
}

function hear(batch: Batch): void {
  const seen = useFurther.getState();

  if (batch.whole || (!seen.isWaiting && batch.number === seen.number + 1)) {
    useFurther.setState(furtherApplied(seen, batch));
  } else if (!seen.isWaiting) {
    useFurther.setState({ isWaiting: true });
    intendFurther({ kind: "again" });
  }
}

export function followFurther(): void {
  carrier.subscribe(hear);
}
