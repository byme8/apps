import type { SDKMessageOrigin, SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import type { SessionFailure, StopReason, Update } from "../../../protocol";
import type { SentMessages } from "./steering";

export type Turn = {
  sent: SentMessages;
  interrupted: boolean;
  end?: Update;
  takenBack?: number[];
  overdue?: NodeJS.Timeout;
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

export const SIGN_IN = /\brun \/login\b/i;

export function newTurn(sent: SentMessages): Turn {
  let finish = () => {};

  const done = new Promise<void>((resolve) => {
    finish = resolve;
  });

  return { sent, interrupted: false, done, finish };
}

export function ends({ origin, user_message_uuids }: SDKResultMessage, turn: Turn): boolean {
  if (user_message_uuids) {
    return turn.sent.hasAnyOf(user_message_uuids);
  }

  return origin === undefined || !OWN_WORK.has(origin.kind);
}

export function readIn(result: SDKResultMessage): string[] | undefined {
  const { user_message_uuid: named, user_message_uuids: listed } = result;
  const isFailure = result.is_error || result.subtype !== "success";

  if (listed || !isFailure) {
    return listed;
  }

  return named === undefined ? [] : [named];
}

export function isEndOfTurn(end: Update): boolean {
  return end.event === "turnEnded" && end.data.reason === "endTurn";
}

export function withUnread(end: Update, unread: number[], continues: boolean): Update {
  if (end.event === "failed") {
    return { ...end, data: { ...end.data, unread } };
  }

  if (end.event !== "turnEnded" || unread.length === 0) {
    return end;
  }

  return { ...end, data: { ...end.data, unread, ...(continues ? { continues } : {}) } };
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

export function ending(result: SDKResultMessage, interrupted: boolean, stderr: string): Update {
  if (interrupted) {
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
