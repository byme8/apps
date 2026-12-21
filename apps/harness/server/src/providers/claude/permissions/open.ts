import type { PermissionResult } from "@anthropic-ai/claude-agent-sdk";

import { fits } from "../../../outgoing";
import type { ToolPatch } from "../../../protocol";
import type { Sink } from "../../provider";
import type { ToolCalls } from "../tools/calls";

type Open<Kept> = { settle: (result: PermissionResult) => void; kept: Kept };
type Opened = { request: number; answered: Promise<PermissionResult> };
type ClosedEvent = "permissionClosed" | "questionClosed";

export type Desk = { calls: ToolCalls; nextRequest: () => number; sink: Sink };

export const STOPPED = "The user stopped the turn.";
export const WITHDRAWN = "The request was withdrawn before the user answered it.";

const TOO_LARGE =
  "This request was too large to show to the user, so it was refused. Split it into smaller steps.";

export function refusedAsTooLarge(desk: Desk, tool: ToolPatch, asked: object): boolean {
  const isTooLarge = !fits({ tool, asked });

  if (isTooLarge) {
    desk.calls.refuse(tool, TOO_LARGE);
  }

  return isTooLarge;
}

export function tooLarge(): PermissionResult {
  return { behavior: "deny", message: TOO_LARGE };
}

export class OpenRequests<Kept> {
  private readonly pending = new Map<number, Open<Kept>>();

  constructor(
    private readonly closedEvent: ClosedEvent,
    private readonly desk: Desk,
  ) {}

  open(tool: string, signal: AbortSignal, kept: Kept): Opened {
    const request = this.desk.nextRequest();

    const answered = new Promise<PermissionResult>((resolve) => {
      const withdraw = () => this.withdraw(request, tool);

      const settle = (result: PermissionResult) => {
        signal.removeEventListener("abort", withdraw);
        resolve(result);
      };

      signal.addEventListener("abort", withdraw, { once: true });
      this.pending.set(request, { settle, kept });
    });

    return { request, answered };
  }

  settle(request: number, resultFor: (kept: Kept) => PermissionResult): void {
    const open = this.pending.get(request);

    if (open) {
      this.close(request, resultFor(open.kept));
    }
  }

  stop(): void {
    for (const request of [...this.pending.keys()]) {
      this.close(request, { behavior: "deny", message: STOPPED, interrupt: true });
    }
  }

  private withdraw(request: number, tool: string): void {
    if (this.close(request, { behavior: "deny", message: WITHDRAWN })) {
      this.desk.sink({ event: this.closedEvent, data: { request } });
      this.desk.calls.withdraw(tool);
    }
  }

  private close(request: number, result: PermissionResult): boolean {
    const open = this.pending.get(request);

    this.pending.delete(request);
    open?.settle(result);

    return open !== undefined;
  }
}
