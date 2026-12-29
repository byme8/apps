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

  return LEAVES.has(intent.kind);
}
