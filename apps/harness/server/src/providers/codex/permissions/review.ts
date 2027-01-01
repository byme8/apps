import type { ToolContent, ToolPatch, ToolStatus } from "../../../protocol";
import { commandLook, filesLook, hostLook, mcpLook } from "../tools/looks";
import { said } from "../tools/results";
import type { Rows } from "../tools/rows";
import { accessLook } from "./access";
import { type Review, type ReviewedAction, reviewTold } from "./types";

const STATUSES: Record<Review["status"], ToolStatus> = {
  inProgress: "inProgress",
  approved: "completed",
  denied: "rejected",
  timedOut: "failed",
  aborted: "withdrawn",
};

const WORDS: Record<Review["status"], string> = {
  inProgress: "Codex\u2019s reviewer is deciding on this.",
  approved: "Approved by Codex\u2019s reviewer.",
  denied: "Refused by Codex\u2019s reviewer.",
  timedOut: "Codex\u2019s reviewer did not decide in time.",
  aborted: "The review by Codex was stopped.",
};

function lookOf(action: ReviewedAction | null | undefined, folder: string) {
  switch (action?.type) {
    case "command":
      return commandLook(action, folder);
    case "execve":
      return commandLook({ command: action.argv.join(" "), cwd: action.cwd }, folder);
    case "writeStdin":
      return {
        ...commandLook({ command: action.stdin }, folder),
        title: "Write to a running command",
      };
    case "applyPatch":
      return filesLook(action.files, folder);
    case "networkAccess":
      return hostLook(action);
    case "mcpToolCall":
      return mcpLook(action.server, action.toolName, {});
    case "requestPermissions":
      return accessLook(action.permissions);
    default:
      return { title: "Review a request", kind: "other" } as const;
  }
}

function wordsOf({ status, riskLevel, rationale }: Review): ToolContent[] {
  const risk = riskLevel ? ` Risk: ${riskLevel}.` : "";
  const why = rationale?.trim() ? `\n\n${rationale.trim()}` : "";

  return said(`${WORDS[status]}${risk}${why}`);
}

export function showReview(rows: Rows, params: unknown): void {
  const { reviewId, targetItemId, review, action } = reviewTold.parse(params);

  const row: ToolPatch = {
    id: targetItemId ?? `review-${reviewId}`,
    ...lookOf(action, rows.folder),
    status: STATUSES[review.status],
  };

  rows.note(row, wordsOf(review));
}
