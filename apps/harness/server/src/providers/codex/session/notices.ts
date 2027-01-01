import { log, logError } from "../../../log";
import type { Sink } from "../../provider";
import {
  type ItemTold,
  errorTold,
  itemTold,
  messageRead,
  planTold,
  saidBy,
  turnStarted,
  usageTold,
} from "../link/types";
import { isAsking } from "../permissions/aside";
import { showReview } from "../permissions/review";
import type { Rows } from "../tools/rows";
import { Messages } from "./messages";

type Noticing = {
  rows: Rows;
  sink: Sink;
  resolved: (params: unknown) => void;
  childItem: (item: ItemTold, isDone: boolean) => boolean;
  asksAside: (item: ItemTold) => boolean;
  turnStarted: (id: string) => void;
  turnCompleted: (params: unknown) => void;
  messageRead: (uuid: string) => void;
  userSaid?: (text: string) => void;
  agentSaid?: (text: string) => void;
  responded?: () => void;
  commandTold: (item: ItemTold, isDone: boolean) => void;
  isCompacting: () => boolean;
  skillsChanged: () => void;
  limitsUpdated: (params: unknown) => void;
  named: (params: unknown) => void;
};

export const REQUEST_RESOLVED = "serverRequest/resolved";

export class Notices {
  private readonly messages: Messages;
  private readonly unknown = new Set<string>();
  private used = 0;

  constructor(private readonly noticing: Noticing) {
    this.messages = new Messages(noticing.sink);
  }

  readonly take = (method: string, params: unknown): void => {
    try {
      this.handle(method, params);
    } catch (error) {
      logError(`codex: a notification ${method}`, error);
    }
  };

  private handle(method: string, params: unknown): void {
    switch (method) {
      case "item/agentMessage/delta":
      case "item/plan/delta":
        return this.messages.messagePart(params);
      case "item/reasoning/summaryTextDelta":
        return this.messages.thoughtPart(params);
      case "item/started":
        return this.started(itemTold.parse(params).item);
      case "item/completed":
        return this.completed(itemTold.parse(params).item);
      case "turn/plan/updated":
        return this.planned(params);
      case "item/autoApprovalReview/started":
      case "item/autoApprovalReview/completed":
        return showReview(this.noticing.rows, params);
      case REQUEST_RESOLVED:
        return this.noticing.resolved(params);
      case "thread/tokenUsage/updated":
        return this.usage(params);
      case "error":
        return log(`codex: an error, will retry: ${errorTold.parse(params).willRetry}`);
      case "skills/changed":
        return this.noticing.skillsChanged();
      case "account/rateLimits/updated":
        return this.noticing.limitsUpdated(params);
      case "thread/name/updated":
        return this.noticing.named(params);
      case "turn/started":
        return this.noticing.turnStarted(turnStarted.parse(params).turn.id);
      case "turn/completed":
        return this.noticing.turnCompleted(params);
      default:
        return this.skip(`the notification ${method}`);
    }
  }

  private started(item: ItemTold): void {
    if (isAsking(item)) {
      return;
    }

    if (item.type === "agentMessage" || item.type === "plan") {
      this.messages.messageStarted(item);
    } else if (!this.noticing.childItem(item, false)) {
      this.noticing.rows.item(item, false);
      this.command(item, false);
    }
  }

  private completed(item: ItemTold): void {
    if (isAsking(item) && this.noticing.asksAside(item)) {
      return;
    }

    switch (item.type) {
      case "agentMessage":
        this.noticing.agentSaid?.(String(item.text));

        return this.messages.messageEnded(item);
      case "plan":
        return this.messages.messageEnded(item);
      case "reasoning":
        return this.messages.thoughtEnded(item);
      case "contextCompaction":
        return this.compacted(String(item.id));
      case "userMessage":
        return this.read(item);
      default:
        if (!this.noticing.childItem(item, true) && !this.noticing.rows.item(item, true)) {
          this.skip(`an item of the type ${item.type}`);
        }

        this.command(item, true);
    }
  }

  private command(item: ItemTold, isDone: boolean): void {
    if (item.type === "commandExecution") {
      this.noticing.commandTold(item, isDone);
    }
  }

  private read(item: ItemTold): void {
    const { clientId } = messageRead.parse(item);

    if (clientId) {
      this.noticing.messageRead(clientId);
    }

    this.noticing.userSaid?.(saidBy(item));
  }

  private compacted(id: string): void {
    const data = { id, automatic: !this.noticing.isCompacting(), before: this.used };

    this.noticing.sink({ event: "compacted", data });
  }

  private planned(params: unknown): void {
    const { plan } = planTold.parse(params);
    const steps = plan.map(({ step, status }) => ({ text: step, progress: status }));

    this.noticing.sink({ event: "plan", data: steps });
  }

  private usage(params: unknown): void {
    const { last, modelContextWindow: size } = usageTold.parse(params).tokenUsage;

    this.used = last.totalTokens;
    this.noticing.responded?.();

    if (size) {
      this.noticing.sink({ event: "usage", data: { used: last.totalTokens, size } });
    }
  }

  private skip(what: string): void {
    if (!this.unknown.has(what)) {
      this.unknown.add(what);
      log(`codex: ${what} is not used and is skipped`);
    }
  }
}
