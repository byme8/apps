import { logError } from "../../../log";
import type { Level } from "../../../protocol/agents";
import type { Sink } from "../../provider";
import type { End, SubAgentList } from "../../sub-agents";
import type { Background } from "../background/background";
import { childEnding } from "../background/told";
import type { Link } from "../link/link";
import { type EndedTurn, type ItemTold, anything, turnCompleted } from "../link/types";
import { PLAN } from "../options/modes";
import { Requests } from "../permissions/requests";
import { Notices } from "../session/notices";
import { failedRow } from "../session/turn";
import { levelOf, stricter } from "../symbols/caller";
import type { OwnServers } from "../tools/own";
import { Rows } from "../tools/rows";
import { Signed } from "./signed";

export type ChildDesk = {
  folder: string;
  sink: Sink;
  list: SubAgentList;
  link: () => Link;
  own: () => OwnServers;
  mode: () => string | undefined;
  isStopping: () => boolean;
  background: Background;
  toldAtOnce: (text: string) => boolean;
  nextRequest: () => number;
  item: (rows: Rows, item: ItemTold, isDone: boolean) => boolean;
};

const ENDS: Record<EndedTurn["status"], End> = {
  completed: "done",
  interrupted: "stopped",
  failed: "failed",
  inProgress: "failed",
};

const nothing = (): void => undefined;

export class Child {
  readonly notices: Notices;
  readonly requests: Requests;
  readonly rows: Rows;
  readonly level: () => Level;
  private turn: string | undefined;
  private isStopped = false;
  private said: string | undefined;

  constructor(
    readonly id: string,
    readonly name: string,
    private readonly desk: ChildDesk,
  ) {
    const { folder, list, link, nextRequest } = desk;
    const sink = new Signed({ id, name, list, sink: desk.sink }).take;
    const began = desk.mode();

    this.level = () => stricter(levelOf(began), levelOf(desk.mode() ?? began));
    this.rows = new Rows({ folder, sink });
    this.rows.own = desk.own();

    this.requests = new Requests({
      ...{ sink, link, nextRequest, rows: this.rows, level: this.level },
      thread: () => id,
      isPlan: () => began === PLAN,
      isStopping: () => this.isStopped || desk.isStopping(),
      tell: nothing,
    });

    this.notices = new Notices({
      rows: this.rows,
      sink,
      resolved: (params) => this.requests.resolved(params),
      childItem: (item, isDone) => desk.item(this.rows, item, isDone),
      asksAside: () => false,
      turnStarted: (turn) => this.turnStarted(turn),
      turnCompleted: (params) => this.turnCompleted(params),
      messageRead: nothing,
      userSaid: (text) => list.did(id, { event: "asked", data: { text } }),
      agentSaid: this.agentSaid,
      commandTold: this.commandTold,
      isCompacting: () => false,
      skillsChanged: nothing,
      limitsUpdated: nothing,
      named: nothing,
    });
  }

  begin(): void {
    if (!this.desk.list.isWorking(this.id)) {
      this.desk.list.begun({ id: this.id, name: this.name });
    }
  }

  async stop(): Promise<void> {
    const { turn: turnId, id: threadId } = this;

    this.isStopped = true;
    this.requests.stop();

    if (turnId === undefined) {
      this.desk.list.ended(this.id, "stopped");

      return;
    }

    try {
      await this.desk.link().request("turn/interrupt", { threadId, turnId }, anything);
    } catch (error) {
      logError("codex: an interrupt of a sub-agent", error);
    }
  }

  closed(): void {
    this.desk.background.commands.threadClosed(this.id);
    this.ended("stopped");
  }

  private ended(end: End, why = ""): void {
    this.turn = undefined;
    this.requests.withdraw(true);
    this.rows.goOn(this.desk.background.commands.turnEnded(this.id));

    if (end === "done") {
      this.rows.clear();
    } else {
      this.rows.withdraw();
    }

    if (this.desk.list.isWorking(this.id) && !this.isStopped && !this.desk.isStopping()) {
      this.tell(end, why);
    }

    this.desk.list.ended(this.id, end);
  }

  private tell(end: End, why: string): void {
    const ending = childEnding({ name: this.name, end, said: this.said, why });

    if (end !== "stopped" || !this.desk.toldAtOnce(ending.text)) {
      this.desk.background.news.add(ending);
    }
  }

  private readonly agentSaid = (text: string): void => {
    this.said = text;
  };

  private readonly commandTold = (item: ItemTold, isDone: boolean): void => {
    const { commands } = this.desk.background;

    if (isDone) {
      commands.completed(item, this.turn === undefined);
    } else {
      commands.started({ thread: this.id, agent: this.name }, item);
    }
  };

  private turnStarted(turn: string): void {
    this.turn = turn;
    this.said = undefined;
    this.isStopped = false;
    this.begin();

    if (this.desk.isStopping()) {
      void this.stop();
    }
  }

  private turnCompleted(params: unknown): void {
    const { data, error } = turnCompleted.safeParse(params);

    if (error) {
      logError("codex: the end of a turn of a sub-agent", error);
    }

    const reason = data?.turn.error;

    if (reason) {
      const { message, additionalDetails: detail } = reason;

      this.rows.show(failedRow("Go on with the task", { message, detail }));
    }

    this.ended(ENDS[data?.turn.status ?? "failed"], reason?.message);
  }
}
