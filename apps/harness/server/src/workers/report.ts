import { stripVTControlCharacters } from "node:util";

import type { CommandRecord } from "./commands";
import type { StepRecord, Story } from "./steps";
import type { Changes, Failure, RunState } from "./types";

const MOST = 1000;
const MOST_STEPS = 300;
const MOST_CAUSE = 300;
const MOST_COMMAND = 160;
const MOST_REFUSAL = 600;
const MOST_CHANGED = 250;
const SHARE = 3;
const LEAST = 80;
const MOST_RUNNING = 3;

const GOES_ON =
  "It goes on by itself. Its report comes to you as a message when it ends, once. " +
  "Do not wait for it, ask for it or start it again: go on with other work, or end your turn.";

export interface Told {
  id: string;
  isNamed?: boolean;
  state: RunState;
  ms: number;
  story: Story;
  commands: CommandRecord[];
  result?: string;
  failure?: Failure;
  changes?: Changes | undefined;
}

const count = (value: number) => value.toLocaleString("en-US");

function duration(ms: number): string {
  if (ms < 60_000) {
    return `${(ms / 1000).toFixed(1)} s`;
  }

  const seconds = Math.round(ms / 1000);

  return `${Math.floor(seconds / 60)} min ${seconds % 60} s`;
}

function ending(ok: boolean | undefined): string {
  if (ok === undefined) {
    return " not finished";
  }

  return ok ? "" : " failed";
}

function stepText({ name, began, ms, ok }: StepRecord): string {
  if (ms === undefined) {
    return `${name} running for ${duration(Date.now() - began)}`;
  }

  return `${name} ${duration(ms)}${ending(ok)}`;
}

function stepsText(steps: StepRecord[]): string {
  let shown = 0;
  let length = 0;

  const textOf = (parent: number): string => {
    const texts: string[] = [];

    for (const one of steps.filter((step) => step.parent === parent)) {
      const own = stepText(one);

      if (length + own.length > MOST_STEPS) {
        break;
      }

      length += own.length + 2;
      shown += 1;

      const below = textOf(one.step);

      texts.push(below ? `${own} (${below})` : own);
    }

    return texts.join(", ");
  };

  const text = textOf(0);
  const left = steps.length - shown;

  return left > 0 ? `${text} and ${count(left)} more steps` : text;
}

function start(text: string, most: number): string {
  return text.length > most ? `${text.slice(0, most - 1)}…` : text;
}

interface Section {
  name: string;
  text: string;
  keep: "start" | "end";
}

function part({ name, text, keep }: Section, most: number): string {
  const whole = `${name}: ${text}`;

  if (whole.length <= most) {
    return whole;
  }

  const note = `${name}, ${count(text.length)} characters, the ${keep} shown:\n`;
  const room = Math.max(most - note.length, 0);

  return note + (keep === "start" ? text.slice(0, room) : text.slice(text.length - room));
}

function output(command: CommandRecord, most: number): string {
  const { number, characters } = command;
  const clean = stripVTControlCharacters(command.tail).trimEnd();

  if (!clean) {
    return `command ${number} printed nothing`;
  }

  const whole = `\ncommand ${number}: ${count(characters)} characters, all shown`;
  const cut = `\ncommand ${number}: ${count(characters)} characters, the end shown`;

  if (characters <= command.tail.length && clean.length + whole.length <= most) {
    return clean + whole;
  }

  const end = clean.slice(-Math.max(most - cut.length, 1));

  return (end.includes("\n") ? end.slice(end.indexOf("\n") + 1) : end) + cut;
}

function causeOf(failure: Failure, command: CommandRecord | undefined): string {
  const line = failure.line === undefined ? "" : ` (line ${failure.line} of the script)`;
  const mostAlone = failure.refused ? MOST_REFUSAL : MOST_CAUSE;
  const most = command ? MOST_COMMAND : mostAlone;

  return start(failure.message, most) + line;
}

const FATE = { changed: "", made: " (new)", deleted: " (deleted)" };

function changedText({ files, leftOut, problem }: Changes): string {
  const missing = problem === undefined ? "" : start(problem, LEAST);

  if (!files.length) {
    return `source files not compared: ${missing}`;
  }

  const total = files.length + leftOut;
  const noun = total === 1 ? "file" : "files";
  const begin = `changed during this run, ${count(total)} source ${noun}: `;
  const shown: string[] = [];
  let length = begin.length + missing.length;

  for (const { address, what } of files) {
    const one = address + FATE[what];

    if (shown.length && length + one.length > MOST_CHANGED - LEAST / 2) {
      break;
    }

    shown.push(start(one, MOST_CHANGED - length));
    length += one.length + 2;
  }

  const left = total - shown.length;
  const more = left > 0 ? ` and ${count(left)} more` : "";

  return `${begin}${shown.join(", ")}${more}${missing && ` (${missing})`}`;
}

export function stillRunning({ id, ms, story, commands }: Omit<Told, "state">): string {
  const running = commands.filter(({ code }) => code === undefined);
  const steps = stepsText(story.steps);

  const lines = running
    .slice(0, MOST_RUNNING)
    .map(({ number, text }) => `at command ${number}: ${start(text, MOST_COMMAND)}`);

  if (running.length > MOST_RUNNING) {
    lines.push(`and ${count(running.length - MOST_RUNNING)} more commands`);
  }

  return start(
    [
      `still running after ${duration(ms)} · run ${id}`,
      ...(steps ? [`steps: ${steps}`] : []),
      ...(lines.length > 0 ? lines : ["at no command just now"]),
      GOES_ON,
    ].join("\n"),
    MOST,
  );
}

export function reportOf(told: Told): string {
  const { id, isNamed = false, state, ms, story, commands } = told;
  const { result, failure, changes } = told;
  const command = commands.find(({ number }) => number === failure?.command);
  const steps = stepsText(story.steps);
  const run = isNamed || commands.some(({ characters }) => characters > 0) ? ` · run ${id}` : "";
  const parts = [`${state} after ${duration(ms)}${run}${steps ? ` · ${steps}` : ""}`];
  const room = () => MOST - parts.join("\n").length - 1;

  if (failure) {
    parts.push(causeOf(failure, command));
  }

  if (changes && room() > LEAST) {
    parts.push(start(changedText(changes), room()));
  }

  const logs = story.logs.join("\n");
  const others = Number(command !== undefined) + Number(result !== undefined);

  if (logs && room() > LEAST) {
    const most = others ? Math.floor(room() / SHARE) : room();

    parts.push(part({ name: "log", text: logs, keep: "end" }, most));
  }

  if (result !== undefined && room() > LEAST) {
    parts.push(part({ name: "result", text: result, keep: "start" }, room()));
  }

  if (command && room() > LEAST) {
    parts.push(output(command, room()));
  }

  return start(parts.join("\n"), MOST);
}
