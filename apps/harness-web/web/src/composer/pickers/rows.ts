import type { AgentCommand, FoundFiles } from "../../link/types";
import type { Word } from "./word";

export type PickRow = { name: string; detail: string; written: string };

export const READING = "Reading files";
export const NO_MATCH = "No files match";
export const CAPPED = "Only the first 50,000 files are listed";

const BLANK = /\s/;

export function commandRows(commands: AgentCommand[], typed: string): PickRow[] {
  const sought = typed.toLowerCase();
  const found = commands.filter(({ name }) => name.toLowerCase().includes(sought));
  const isFirst = ({ name }: AgentCommand): boolean => name.toLowerCase().startsWith(sought);

  return [...found.filter(isFirst), ...found.filter((one) => !isFirst(one))].map((command) => ({
    name: `/${command.name}`,
    detail: command.description.trim().split(/\s+/).join(" "),
    written: `/${command.name}`,
  }));
}

export function writtenPath(path: string): string {
  return BLANK.test(path) ? `@"${path}"` : `@${path}`;
}

export function fileRow(path: string): PickRow {
  const cut = path.lastIndexOf("/");

  return {
    name: path.slice(cut + 1),
    detail: path.slice(0, Math.max(0, cut)),
    written: writtenPath(path),
  };
}

export function noteOf(word: Word, found: FoundFiles | null, isAnswered: boolean): string | null {
  if (word.source !== "files" || !found) {
    return null;
  }

  if (found.state === "reading") {
    return READING;
  }

  if (found.paths.length === 0) {
    return isAnswered ? NO_MATCH : null;
  }

  return found.isCapped ? CAPPED : null;
}

export function hintOf(text: string, commands: AgentCommand[]): string | null {
  const [, name, rest] = /^\/(\S*)\s([^]*)$/.exec(text) ?? [];
  const command = commands.find((one) => one.name === name);

  return rest?.trim() === "" ? (command?.hint ?? null) : null;
}
