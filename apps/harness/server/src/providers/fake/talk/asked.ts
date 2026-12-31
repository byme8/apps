import type { LookUp } from "../../../protocol";

const FIND = /^find\s+(.+)$/i;
const READ = /^read\s+(\d+)\s+(\d+)(?:\s+(\d+))?$/i;
const RUN = /^run\s+(\S+)$/i;
const FENCE_RUN = /`+/g;

export function lookUpAsked(line: string): LookUp | undefined {
  const words = FIND.exec(line)?.[1];

  if (words !== undefined) {
    return { kind: "search", words };
  }

  const id = RUN.exec(line)?.[1];

  if (id !== undefined) {
    return { kind: "run", id };
  }

  const [, position, count, from] = READ.exec(line) ?? [];

  if (position === undefined || count === undefined) {
    return undefined;
  }

  const rest = from === undefined ? {} : { from: Number(from) };

  return { kind: "read", position: Number(position), count: Number(count), ...rest };
}

export function quotedContext(context: string | undefined): string {
  if (context === undefined) {
    return "I got no context.";
  }

  const runs = context.match(FENCE_RUN) ?? [];
  const fence = "`".repeat(Math.max(2, ...runs.map((run) => run.length)) + 1);

  return `${fence}text\n${context}\n${fence}`;
}

export function contextCounted(context: string): string {
  return `I got ${[...context].length.toLocaleString("en-US")} characters of context.`;
}
