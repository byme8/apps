import type { Outcome, Row } from "../../link/types";

export type ToolRow = Extract<Row, { kind: "tool" }>;

const WORDS: Record<Outcome, string | undefined> = {
  running: undefined,
  done: undefined,
  failed: "Failed",
  declined: "Declined",
  rejected: "Rejected",
  withdrawn: "Withdrawn",
  cancelled: "Cancelled",
};

export function wordOf({ asks, outcome }: ToolRow, inTurn: boolean): string | undefined {
  if (asks) {
    return asks === "permission" ? "Needs permission" : "Needs an answer";
  }

  return outcome === "running" && !inTurn ? "Not finished" : WORDS[outcome];
}

export function titleOf({ title }: ToolRow): string {
  return title.replaceAll("\n", " ");
}

export function pathIn(title: string, file: string): { start: number; end: number } | null {
  const parts = file.split("/");

  for (const at of parts.keys()) {
    const path = parts.slice(at).join("/");
    const start = path === "" ? -1 : title.lastIndexOf(path);

    if (start >= 0) {
      return { start, end: start + path.length };
    }
  }

  return null;
}

export function nameOf(row: ToolRow, inTurn: boolean): string {
  const { asks, outcome, path } = row;
  const silent = outcome === "done" ? "done" : "running";
  const word = asks || outcome !== "done" ? wordOf(row, inTurn) : undefined;

  return [titleOf(row), path, word?.toLowerCase() ?? silent].filter(Boolean).join(", ");
}
