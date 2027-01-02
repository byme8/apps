import type { Apparatus, BoardCard, BoardColumn, BoardLabel } from "../link/types";

export const COLUMNS: { column: BoardColumn; name: string }[] = [
  { column: "waiting", name: "Waiting" },
  { column: "working", name: "Working" },
  { column: "needsYou", name: "Needs you" },
  { column: "done", name: "Done" },
];

export const LABELS: Record<BoardLabel, string> = {
  permission: "Permission",
  question: "Question",
  message: "Message",
  result: "Result",
  reply: "Reply",
  stopped: "Stopped",
  failed: "Failed",
};

export const NO_LEADER = "No agent that can lead the others is ready.";

const ON_TIP = "Back to the sidebar";
const OFF_TIP = "Show all threads on a board and give tasks to one agent";
const STARTING = "Harness is still starting.";

export function whyBlocked({ isOn, blocked }: Apparatus, isListed: boolean): string | null {
  if (isOn) {
    return null;
  }

  if (blocked === "noAgent") {
    return NO_LEADER;
  }

  return blocked === "starting" || !isListed ? STARTING : null;
}

export function tipOf(isOn: boolean): string {
  return isOn ? ON_TIP : OFF_TIP;
}

export function nameOfCard({ column, label, title, line, parent, folder }: BoardCard): string {
  const place = COLUMNS.find((known) => known.column === column)?.name;
  const state = column === "needsYou" && label ? LABELS[label] : place;

  return [state, title, line, parent && `under ${parent}`, folder].filter(Boolean).join(", ");
}
