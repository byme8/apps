import type { Work } from "../../link/types";
import { lasted } from "../amounts";

const LONGEST_COMMAND = 600;
const SECOND = 1_000;
const AND = new Intl.ListFormat("en-GB");

export const KINDS: Record<Work["kind"], string> = {
  command: "Command",
  monitor: "Monitor",
  process: "Process that left its command",
  worker: "Worker",
};

function cut(text: string): string {
  return text.length > LONGEST_COMMAND ? `${text.slice(0, LONGEST_COMMAND)}…` : text;
}

function isSame(one: string, other: string): boolean {
  const [first, second] = [one, other].map((text) => text.split(/\s+/).join(" ").trim());

  return first === second;
}

function limitOf({ started, until, state }: Work): string[] {
  if (until === null || state !== "working") {
    return [];
  }

  return [`Ends after ${lasted(Math.round((until - started) / SECOND))} at the latest`];
}

function counted(count: number, name: string): string[] {
  return count === 0 ? [] : [`${count} ${name}${count === 1 ? "" : "s"}`];
}

export function runningLine(work: Work[]): string {
  const monitors = work.filter(({ kind }) => kind === "monitor").length;

  const workers = work.filter(({ kind }) => kind === "worker").length;

  const counts = [
    ...counted(work.length - monitors - workers, "background command"),
    ...counted(monitors, "monitor"),
    ...counted(workers, "worker"),
  ];

  return `${AND.format(counts)} ${work.length === 1 ? "is" : "are"} running`;
}

export function tipOf(work: Work): string {
  const { kind, name, command, agent } = work;
  const isRepeated = command !== null && isSame(command, name);
  const from = kind === "process" ? "Started by: " : "";

  return [
    KINDS[kind],
    cut(isRepeated ? command : name),
    ...(command === null || isRepeated ? [] : [from + cut(command)]),
    ...(agent === null ? [] : [`Sub-agent: ${agent}`]),
    ...limitOf(work),
  ].join("\n");
}
