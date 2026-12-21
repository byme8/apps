import type { SDKMessageOrigin, SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import type { SessionFailure, StopReason, Update } from "../../../protocol";

export type Turn = {
  message: string;
  interrupted: boolean;
  done: Promise<void>;
  finish: () => void;
};

const OWN_WORK: ReadonlySet<SDKMessageOrigin["kind"]> = new Set<SDKMessageOrigin["kind"]>([
  "task-notification",
  "peer",
  "coordinator",
  "observer",
  "observer-activity",
]);

const SIGN_IN = /\brun \/login\b/i;

export function newTurn(message: string): Turn {
  let finish = () => {};

  const done = new Promise<void>((resolve) => {
    finish = resolve;
  });

  return { message, interrupted: false, done, finish };
}

export function ends(result: SDKResultMessage, turn: Turn): boolean {
  const isOwnWork = result.origin !== undefined && OWN_WORK.has(result.origin.kind);

  if (!isOwnWork) {
    return true;
  }

  return result.user_message_uuids?.includes(turn.message) === true;
}

function ended(reason: StopReason): Update {
  return { event: "turnEnded", data: { reason } };
}

function failed({ kind, message, detail }: Omit<SessionFailure, "sessionEnded">): Update {
  return { event: "failed", data: { kind, message, detail, sessionEnded: false } };
}

function saidIn(result: SDKResultMessage): string {
  return result.subtype === "success" ? result.result : result.errors.join("\n");
}

function hasFailed(result: SDKResultMessage): boolean {
  const hasCompleted = result.subtype === "success" && result.terminal_reason === "completed";

  return result.is_error && !hasCompleted;
}

function ranOutOfTurns({ subtype }: SDKResultMessage): boolean {
  return subtype !== "success" && subtype !== "error_during_execution";
}

export function ending(result: SDKResultMessage, turn: Turn, stderr: string): Update {
  if (turn.interrupted) {
    return ended("cancelled");
  }

  if (result.stop_reason === "refusal") {
    return ended("refusal");
  }

  const said = saidIn(result);

  if (result.is_error && SIGN_IN.test(said)) {
    return failed({ kind: "signIn", message: said, detail: "" });
  }

  if (result.stop_reason === "max_tokens") {
    return ended("maxTokens");
  }

  if (hasFailed(result)) {
    const message = said || result.subtype.replaceAll("_", " ");

    return failed({ kind: "agent", message, detail: stderr });
  }

  return ended(ranOutOfTurns(result) ? "maxTurnRequests" : "endTurn");
}
