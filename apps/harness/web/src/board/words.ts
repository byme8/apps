import type { Apparatus, BoardCard, BoardColumn, BoardLabel, BoardPlace } from "../link/types";

export const COLUMNS: { column: BoardColumn; name: string }[] = [
  { column: "ready", name: "Ready" },
  { column: "working", name: "Working" },
  { column: "needsYou", name: "Needs you" },
  { column: "parked", name: "Parked" },
  { column: "done", name: "Done" },
];

export const STACK = [...COLUMNS].sort((one, other) => {
  return Number(other.column === "needsYou") - Number(one.column === "needsYou");
});

export const LABELS: Record<BoardLabel, string> = {
  permission: "Permission",
  question: "Question",
  message: "Message",
  failed: "Failed",
  decide: "Decide",
  check: "Check",
  reply: "Reply",
  stopped: "Stopped",
  waiting: "Waiting",
};

export const PLACES: BoardPlace[] = ["ready", "needsYou", "parked", "done"];

export function nameOfColumn(column: BoardColumn): string {
  return COLUMNS.find((known) => known.column === column)?.name ?? "";
}

type Placed = Pick<BoardCard, "column" | "label">;

export function placeOf({ column, label }: Placed): string {
  return label ? `${nameOfColumn(column)}, ${LABELS[label]}` : nameOfColumn(column);
}

export function canGoTo(card: BoardCard, to: BoardColumn): boolean {
  const { canMove, canBeReady, column } = card;

  return canMove && column !== to && to !== "working" && (to !== "ready" || canBeReady);
}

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

export function nameOfCard(card: BoardCard): string {
  const { column, label, title, line, risk, progress, parent, forkedFrom, folder } = card;
  const state = label ? LABELS[label] : nameOfColumn(column);
  const under = parent && `under ${parent}`;
  const origin = forkedFrom && `forked from ${forkedFrom}`;

  return [state, title, line, risk, progress, origin, under, folder].filter(Boolean).join(", ");
}

export function nameOfBox(forkOf: string | null): string {
  return forkOf === null ? "New task" : `New thread with a copy of ${forkOf}`;
}
