import type { Intent } from "./types";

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

export function isLeaving(intent: Intent): boolean {
  if (intent.kind === "compose") {
    return ["moveDraft", "pickAgent", "pasteFiles"].includes(intent.act.kind);
  }

  if (intent.kind === "board") {
    return intent.act.kind !== "done";
  }

  return LEAVES.has(intent.kind);
}
