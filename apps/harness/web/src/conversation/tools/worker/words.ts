import { lasted } from "../../../details/amounts";
import type { WorkerProgress, WorkerRun, WorkerState } from "../../../link/types";
import { titleOf, type ToolRow, wordOf } from "../words";
import { failedIn, firstLine, type Tree } from "./tree";

const SECOND = 1_000;
const MINUTE = 60 * SECOND;
const SHORTEST = 100;

const ENDS: Partial<Record<WorkerState, string>> = {
  failed: "Failed",
  refused: "Refused",
  stopped: "Stopped",
  lost: "Not finished",
};

export type Asked = { row: ToolRow; run: WorkerRun; inTurn: boolean };

export function endWord({ row, run, inTurn }: Asked): string | undefined {
  if (row.asks) {
    return wordOf(row, inTurn);
  }

  return run.state === "ok" ? undefined : (ENDS[run.state] ?? wordOf(row, inTurn));
}

export function isBad({ outcome }: ToolRow, { state }: WorkerRun): boolean {
  return state === "failed" || state === "refused" || (state === "asked" && outcome === "failed");
}

function latestIn({ items }: WorkerRun): string {
  const command = items.findLast((item) => item.kind === "command");
  const step = items.findLast((item) => item.kind === "step");

  return (command?.text ?? step?.name ?? "").replaceAll("\n", " ");
}

export function detailOf({ outcome }: ToolRow, run: WorkerRun, { nodes, error }: Tree): string {
  switch (run.state) {
    case "asked":
      return outcome === "failed" ? "Did not start" : "";
    case "running":
      return latestIn(run);
    case "ok":
      return firstLine(run.result ?? "");
    case "failed":
    case "refused": {
      const step = failedIn(nodes);

      return step ? `in ${step.item.name}` : firstLine(error ?? "");
    }
    default:
      return "";
  }
}

export function refusedIn({ state, items }: WorkerRun): string | null {
  const count = items.filter(({ kind }) => kind === "refusal").length;

  return state === "ok" && count > 0 ? `${count} refused` : null;
}

export function filesIn(count: number, what = "file"): string {
  return `${count} ${what}${count === 1 ? "" : "s"}`;
}

export function changedIn({ state, changes }: WorkerRun): string | null {
  const count = changes ? changes.files.length + changes.leftOut : 0;

  return state === "running" || count === 0 ? null : `${filesIn(count)} changed`;
}

export function spokenName(asked: Asked, detail: string): string {
  const { row, run } = asked;
  const silent = run.state === "ok" ? "done" : "running";
  const word = endWord(asked)?.toLowerCase() ?? silent;

  return [titleOf(row), detail, refusedIn(run), changedIn(run), word].filter(Boolean).join(", ");
}

export function timeOf(ms: number, isRunning: boolean): string {
  if (isRunning || ms >= MINUTE) {
    return lasted(Math.floor(ms / SECOND));
  }

  return ms < SHORTEST ? "<0.1s" : `${(ms / SECOND).toFixed(1)}s`;
}

function rounded(count: number): string {
  return String(Math.round(count * 10) / 10);
}

export function amountOf({ done, total, label }: WorkerProgress): string {
  return [`${rounded(done)}/${rounded(total)}`, label].filter(Boolean).join(" ");
}

export function endsAt({ state, started, ms }: WorkerRun, now: number): number | null {
  if (state === "running") {
    return now;
  }

  return started === null || ms === null ? null : started + ms;
}
