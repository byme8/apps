import { logError } from "../../../log";
import { fits } from "../../../outgoing";
import type { ToolPatch } from "../../../protocol";
import type { Level } from "../../../protocol/agents";
import { requireChoice } from "../../checks";
import type { Sink } from "../../provider";
import type { Link } from "../link/link";
import type { FrameId } from "../link/types";
import { said } from "../tools/results";
import type { Rows } from "../tools/rows";
import { type Asking, accessAsk, changeAsk, commandAsk } from "./asks";
import { type Ask, tooLargeRow } from "./choices";
import { type Refusal, acceptedAtOnce, formAsk } from "./forms";
import { type Said, ownAsk } from "./holding";
import { Questions } from "./questions";
import { resolved } from "./types";

type Open = Ask & { frame?: FrameId; send: (reply: object) => void };

type Desk = {
  rows: Rows;
  sink: Sink;
  link: () => Link;
  thread: () => string;
  level: () => Level;
  isPlan: () => boolean;
  isStopping: () => boolean;
  nextRequest: () => number;
  tell: (text: string, wakes: boolean) => void;
};

export const TURN_ENDED = "The turn has ended.";

const PLAN_CHANGES_NOTHING = "Declined by Harness: nothing is changed in Plan.";
const FILE_CHANGE = "item/fileChange/requestApproval";
const FORM = "mcpServer/elicitation/request";
const QUESTION = "item/tool/requestUserInput";

const ASKS: Record<string, (asking: Asking) => Ask | Refusal> = {
  "item/commandExecution/requestApproval": commandAsk,
  [FILE_CHANGE]: changeAsk,
  "item/permissions/requestApproval": accessAsk,
  [FORM]: formAsk,
};

export class Requests {
  readonly questions: Questions;
  private readonly open = new Map<number, Open>();
  private going = new AbortController();

  constructor(private readonly desk: Desk) {
    this.questions = new Questions(desk);
  }

  readonly take = (frame: FrameId, method: string, params: unknown): boolean => {
    const ask = Object.hasOwn(ASKS, method) ? ASKS[method] : undefined;

    try {
      if (method === QUESTION) {
        this.questions.ask(frame, params);

        return true;
      }

      if (!ask) {
        return false;
      }

      const accepted = method === FORM && acceptedAtOnce(params, this.desk);

      if (accepted) {
        this.desk.link().reply(frame, accepted);

        return true;
      }

      const asked = ask({ frame, params, rows: this.desk.rows });

      if (method === FILE_CHANGE && this.desk.isPlan()) {
        this.refuse(frame, asked.tool, PLAN_CHANGES_NOTHING);
      } else {
        this.ask(frame, asked);
      }

      return true;
    } catch (error) {
      logError(`codex: the request ${method}`, error);

      return false;
    }
  };

  get signal(): AbortSignal {
    return this.desk.isStopping() ? AbortSignal.abort() : this.going.signal;
  }

  askOwn(tool: ToolPatch, call: AbortSignal | undefined): Promise<Said> {
    if (this.desk.isStopping() || call?.aborted) {
      return Promise.resolve("stopped");
    }

    return new Promise((resolve) => {
      const held = { link: this.desk.link(), thread: this.desk.thread() };
      const own = ownAsk(tool, held, resolve);

      this.offer(own);
      call?.addEventListener("abort", () => this.withdrawOnly(own), { once: true });
    });
  }

  answer(request: number, choice: string): void {
    const open = this.open.get(request);

    if (!open) {
      return;
    }

    requireChoice(open.offers, choice);

    const offer = open.offers.find(({ id }) => id === choice);

    if (offer) {
      this.close(request, open, offer.reply);
      this.desk.rows.settle(open.tool.id, offer.allows);
    }
  }

  resolved(params: unknown): void {
    const { requestId } = resolved.parse(params);

    this.questions.resolved(requestId);

    for (const [request, open] of this.open) {
      if (open.frame === requestId) {
        this.open.delete(request);
        this.withdrawn(request, open);
      }
    }
  }

  stop(): void {
    this.questions.stop();
    this.endCalls();

    for (const [request, open] of [...this.open]) {
      this.close(request, open, open.stop);
    }
  }

  withdraw(isAsideToo: boolean): void {
    this.questions.withdraw(isAsideToo);
    this.endCalls(isAsideToo ? undefined : TURN_ENDED);

    this.withdrawOnly();
  }

  showAgain(): void {
    this.questions.showAgain();

    for (const [request, open] of this.open) {
      this.show(request, open);
    }
  }

  forget(): void {
    this.questions.forget();
    this.endCalls();

    for (const { frame, send, stop } of this.open.values()) {
      if (frame === undefined) {
        send(stop);
      }
    }

    this.open.clear();
  }

  private ask(frame: FrameId, ask: Ask | Refusal): void {
    if (!("offers" in ask)) {
      this.desk.link().reply(frame, ask.reply);
      this.desk.rows.show(ask.tool);

      return;
    }

    const send = (reply: object) => {
      this.desk.link().reply(frame, reply);
    };

    this.offer({ ...ask, frame, send });
  }

  private offer(open: Open): void {
    const { tool, offers, stop, send } = open;

    if (this.desk.isStopping()) {
      send(stop);

      return;
    }

    const choices = offers.map(({ id, name, allows }) => ({ id, name, allows }));

    if (!fits({ tool, choices })) {
      send(offers.find(({ allows }) => !allows)?.reply ?? stop);

      this.desk.rows.show(tooLargeRow(tool.id));

      return;
    }

    const request = this.desk.nextRequest();

    this.open.set(request, open);
    this.show(request, open);
  }

  private show(request: number, { tool, offers }: Ask): void {
    const shown = { ...tool, status: "pending" } as const;
    const choices = offers.map(({ id, name, allows }) => ({ id, name, allows }));

    this.desk.sink({ event: "permission", data: { request, tool: shown, choices } });
  }

  private refuse(frame: FrameId, tool: ToolPatch, why: string): void {
    this.desk.link().reply(frame, { decision: "decline" });
    this.desk.rows.note({ ...tool, status: "rejected" }, said(why));
  }

  private endCalls(reason?: string): void {
    this.going.abort(reason);
    this.going = new AbortController();
  }

  private withdrawOnly(only?: Open): void {
    for (const [request, open] of [...this.open]) {
      if (only === undefined || open === only) {
        this.close(request, open, open.stop);
        this.withdrawn(request, open);
      }
    }
  }

  private close(request: number, { send }: Open, reply: object): void {
    this.open.delete(request);
    send(reply);
  }

  private withdrawn(request: number, { tool }: Open): void {
    this.desk.sink({ event: "permissionClosed", data: { request } });
    this.desk.rows.show({ id: tool.id, status: "withdrawn" });
  }
}
