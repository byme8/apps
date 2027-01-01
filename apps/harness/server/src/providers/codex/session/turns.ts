import { logError } from "../../../log";
import { RequestError, type Update } from "../../../protocol";
import type { Message, Sink } from "../../provider";
import type { Background } from "../background/background";
import { isCompact } from "../commands";
import { anything, turnCompleted } from "../link/types";
import type { Requests } from "../permissions/requests";
import type { Rows } from "../tools/rows";
import { isOurs, ourMessage } from "./given";
import { Sending, type SendingDesk } from "./sending";
import { noTurn, refusalOf } from "./steering";
import { Turn, ending, failed, failedRow, withUnread } from "./turn";

type Desk = SendingDesk & {
  sink: Sink;
  rows: Rows;
  requests: () => Requests;
  isOver: () => boolean;
  detail: () => string;
  marked: (mark: string) => void;
  background: Background;
  closedAll: () => void;
};

export class Turns {
  running: Turn | undefined;

  private readonly sending: Sending;

  constructor(private readonly desk: Desk) {
    this.sending = new Sending(desk);
  }

  prompt(message: Message): void {
    const { running } = this;

    if (!running) {
      this.start(message);
    } else if (running.isOwn) {
      running.isOwn = false;
      this.desk.background.set("turn", false);
      void this.join(running, message);
    } else {
      throw new RequestError("badRequest", "A turn is already running.");
    }
  }

  async steer(message: Message): Promise<void> {
    const { running: turn } = this;
    const cannot = !turn || turn.isOwn || turn.isCompacting || isCompact(message);

    if (cannot || turn.interrupted) {
      throw noTurn();
    }

    const turnId = await turn.named;

    if (turnId === undefined || turn.interrupted) {
      throw noTurn();
    }

    turn.steered.sent(message.uuid, message.id);

    try {
      await this.sending.steer(turnId, message);
    } catch (error) {
      throw refusalOf(error);
    }

    turn.steered.accepted(message.uuid);

    if (turn.isOver && !turn.steered.isRead(message.uuid)) {
      throw noTurn();
    }
  }

  read(uuid: string): void {
    const message = this.running?.steered.read(uuid);

    if (message !== undefined) {
      this.desk.sink({ event: "read", data: { message } });
    }
  }

  tell(text: string, wakes: boolean): boolean {
    const { running } = this;

    if (running) {
      void this.join(running, ourMessage(text));
    } else if (wakes && !this.desk.isOver()) {
      this.start(ourMessage(text), true);
    }

    return running !== undefined;
  }

  async interrupt(): Promise<void> {
    const { running } = this;

    if (running) {
      running.interrupted = true;
    }

    this.desk.requests().stop();

    if (!running) {
      return;
    }

    const turnId = await running.named;

    if (turnId === undefined) {
      return;
    }

    try {
      const params = { threadId: this.desk.thread(), turnId };

      await this.desk.link().request("turn/interrupt", params, anything);
      await running.done;
    } catch (error) {
      logError("codex: an interrupt", error);
    }
  }

  completed(params: unknown): void {
    const { data, error } = turnCompleted.safeParse(params);

    if (error) {
      logError("codex: the end of a turn", error);
    }

    if (data && this.running) {
      this.desk.marked(data.turn.id);
    }

    if (this.running) {
      this.conclude(this.running, ending(data?.turn, this.running.interrupted));
    }
  }

  lost(): void {
    this.running?.end();
    this.running = undefined;
  }

  private start(message: Message, isOwn = false): Turn {
    const turn = new Turn(this.desk.choices()?.mode, isOwn, isCompact(message));

    this.running = turn;

    if (isOwn) {
      this.desk.background.set("turn", true);
    }

    void this.begin(turn, message);

    return turn;
  }

  private async begin(turn: Turn, message: Message): Promise<void> {
    try {
      if (turn.isCompacting) {
        await this.sending.compact(message);
      } else {
        turn.started(await this.sending.start(message));
      }
    } catch (error) {
      const reason = error instanceof Error ? error.message : "The turn did not start.";

      this.desk.background.news.notCarried();

      if (this.running === turn && !this.desk.isOver()) {
        this.conclude(turn, failed(reason, this.desk.detail()));
      }
    }
  }

  private async join(turn: Turn, message: Message): Promise<void> {
    turn.late.push(message);

    if (turn.isCompacting || isCompact(message)) {
      return;
    }

    const expectedTurnId = await turn.named;

    if (expectedTurnId === undefined || !turn.late.includes(message)) {
      return;
    }

    try {
      await this.sending.steer(expectedTurnId, message);
      turn.late = turn.late.filter((waiting) => waiting !== message);
    } catch (error) {
      logError("codex: a message for the running turn", error);
    }
  }

  private conclude(turn: Turn, end: Update): void {
    const choices = this.desk.choices();
    const isWhole = end.event === "turnEnded" && end.data.reason !== "cancelled";
    const late = isWhole ? turn.late : [];
    const prompt = late.find((message) => !isOurs(message.uuid));

    this.desk.requests().withdraw(!isWhole);
    this.desk.rows.goOn(this.desk.background.commands.turnEnded(this.desk.thread()));
    this.desk.rows.clear();
    this.running = undefined;

    if (choices && turn.mode !== choices.mode) {
      this.desk.sink({ event: "options", data: choices.list() });
    }

    this.tellEnd(turn, prompt ? undefined : withUnread(end, turn.steered.unread()));
    turn.end();

    if (!isWhole) {
      this.desk.closedAll();
    }

    this.goOn(turn, late, prompt);
    this.desk.background.news.rested(isWhole);
  }

  private tellEnd({ isOwn }: Turn, end: Update | undefined): void {
    if (end && !isOwn) {
      this.desk.sink(end);
    } else if (end?.event === "failed") {
      this.desk.rows.show(failedRow("Go on with your answer", end.data));
    }

    if (isOwn) {
      this.desk.background.set("turn", false);
    }
  }

  private goOn(ended: Turn, late: Message[], prompt: Message | undefined): void {
    const first = prompt ?? late[0];

    if (!first) {
      return;
    }

    const next = this.start(first, !prompt);

    next.steered.takeOver(ended.steered);

    for (const message of late.filter((waiting) => waiting !== first)) {
      void this.join(next, message);
    }
  }
}
