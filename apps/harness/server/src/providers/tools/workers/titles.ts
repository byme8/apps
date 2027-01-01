import { type Fields, text } from "../../fields";

function firstLine(value: unknown): string | undefined {
  return text(value)?.trim().split("\n", 1)[0]?.trimEnd() || undefined;
}

export function workerTitle({ name }: Fields): string {
  return firstLine(name) ?? "Run a worker";
}

export function outputTitle({ command, around }: Fields): string {
  if (around) {
    return `Search the output of command ${String(command)} for \u201C${text(around) ?? ""}\u201D`;
  }

  return `Read the output of command ${String(command)}`;
}
