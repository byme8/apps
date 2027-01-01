import { randomUUID } from "node:crypto";

import type { ToolPatch, Update } from "../../../protocol";
import type { Message } from "../../provider";
import type { EndedTurn } from "../link/types";
import { said } from "../tools/results";
import { SteeredMessages } from "./steering";

const SIGNED_OUT = "unauthorized";
const NOT_AUTHORISED = 401;
const UNREADABLE = "Codex ended the turn in a form that is not known.";

export class Turn {
  late: Message[] = [];
  readonly steered = new SteeredMessages();
  isOver = false;
  interrupted = false;
  changing: Promise<void> = Promise.resolve();
  readonly done: Promise<void>;
  readonly named: Promise<string | undefined>;
  private finish: () => void = () => undefined;
  private name: (id: string | undefined) => void = () => undefined;

  constructor(
    public mode: string | undefined,
    public isOwn = false,
    readonly isCompacting = false,
  ) {
    this.done = new Promise((resolve) => {
      this.finish = resolve;
    });

    this.named = new Promise((resolve) => {
      this.name = resolve;
    });
  }

  started(id: string): void {
    this.name(id);
  }

  end(): void {
    this.isOver = true;
    this.name(undefined);
    this.finish();
  }
}

export function hasStatus(info: unknown, status: number): boolean {
  const reasons = typeof info === "object" && info ? Object.values(info) : [];

  return reasons.some((reason: { httpStatusCode?: unknown } | null) => {
    return reason?.httpStatusCode === status;
  });
}

export function isSignedOut(info: unknown): boolean {
  return info === SIGNED_OUT || hasStatus(info, NOT_AUTHORISED);
}

export function failed(message: string, detail = "", needsSignIn = false): Update {
  const kind = needsSignIn ? "signIn" : "agent";

  return { event: "failed", data: { kind, message, detail, sessionEnded: false } };
}

type Reason = { message: string; detail?: string | null | undefined };

export function failedRow(title: string, { message, detail }: Reason): ToolPatch {
  return {
    id: `failed-${randomUUID()}`,
    title,
    kind: "other",
    status: "failed",
    content: [...said(message), ...said(detail)],
  };
}

export function withUnread(end: Update, unread: number[]): Update {
  if (end.event === "failed") {
    return { ...end, data: { ...end.data, unread } };
  }

  if (end.event !== "turnEnded" || unread.length === 0) {
    return end;
  }

  return { ...end, data: { ...end.data, unread } };
}

export function ending(ended: EndedTurn | undefined, wasInterrupted: boolean): Update {
  if (wasInterrupted || ended?.status === "interrupted") {
    return { event: "turnEnded", data: { reason: "cancelled" } };
  }

  if (!ended) {
    return failed(UNREADABLE);
  }

  if (ended.status === "completed") {
    return { event: "turnEnded", data: { reason: "endTurn" } };
  }

  const { error } = ended;
  const message = error?.message ?? "Codex ended the turn without a reason.";

  return failed(message, error?.additionalDetails ?? "", isSignedOut(error?.codexErrorInfo));
}
