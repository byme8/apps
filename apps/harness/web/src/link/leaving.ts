import type { BoardAct, Intent } from "./types";

const LEAVES = new Set<Intent["kind"]>([
  "stop",
  "open",
  "new",
  "addFolder",
  "walk",
  "rename",
  "remove",
  "decide",
  "quit",
  "newUnder",
  "newIn",
  "settle",
  "show",
  "fork",
]);

function leavesByBoard(act: BoardAct): boolean {
  if (act.kind === "move") {
    return act.to === "done";
  }

  return ["switch", "showBoard", "showMain", "newTask"].includes(act.kind);
}

export function isLeaving(intent: Intent): boolean {
  if (intent.kind === "compose") {
    return ["moveDraft", "pickAgent", "pasteFiles"].includes(intent.act.kind);
  }

  if (intent.kind === "board") {
    return leavesByBoard(intent.act);
  }

  return LEAVES.has(intent.kind);
}
