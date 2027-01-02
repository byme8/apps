import type { SDKMessage, SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import { RequestError, type Update } from "../../../protocol";
import { within } from "../../process";
import type { Sink } from "../../provider";
import { Behind } from "../../tools/workers/behind";
import { Background } from "./background";
import { SentMessages } from "./steering";
import { SubAgents } from "./sub-agents";
import { Tasks } from "./tasks";
import { type Turn, ending, ends, isEndOfTurn, newTurn, readIn, withUnread } from "./turn";
import type { Start } from "./types";

export type Agent = {
  interrupt(cancelsSteered: boolean): Promise<string[]>;
  stopAsking(): void;
  stderr(): string;
  abandon(reason: string): void;
};

const SETTLE_WAIT_MS = 5_000;

const NOT_GIVEN_BACK =
  "Claude Agent did not give back a message that was steered, so its session was ended. " +
  "Press Retry to open it again.";

export class Turns {
  private turn: Turn | undefined;
  private readonly background: Background;
  private readonly subAgents: SubAgents;
  private readonly tasks: Tasks;
  private readonly behind: Behind;
  private wasStopped = false;

  constructor(
    private readonly agent: Agent,
    private readonly sink: Sink,
    folder: string,
  ) {
    this.background = new Background(sink, (result) => {
      return ending(result, this.wasStopped, agent.stderr());
    });

    this.subAgents = new SubAgents(sink, folder);
    this.tasks = new Tasks(sink, (id) => this.subAgents.nameOf(id));

    this.behind = new Behind({
      began: (task) => this.tasks.add(task),
      ended: (id, state) => this.tasks.addedEnded(id, state),
      counted: (count) => this.background.goOn(count),
      leave: (shells) => sink({ event: "runShells", data: { shells } }),
    });
  }

  withRuns(start: Start): Start & { behind: Behind } {
    return { ...start, behind: this.behind };
  }

  stopRun(id: string): boolean {
    return this.behind.stop(id);
  }

  isStopping(): boolean {
    return this.turn?.interrupted === true || this.isHidden();
  }

  isHidden(): boolean {
    return this.turn?.takenBack !== undefined;
  }

  begin(uuid: string, id: number): void {
    if (this.turn) {
      throw new RequestError("badRequest", "A turn is already running.");
    }

    this.turn = newTurn(SentMessages.prompt(uuid, id));
    this.wasStopped = false;
    this.subAgents.begin();
    this.tasks.begin();
  }

  steer(uuid: string, id: number): void {
    if (!this.turn || this.turn.end || this.isStopping()) {
      throw new RequestError("noTurn", "No turn is running.");
    }

    this.turn.sent.steered(uuid, id);
  }

  async stop(): Promise<void> {
    this.wasStopped = true;

    if (this.turn) {
      this.turn.interrupted = true;
      await this.interrupt(this.turn);
    } else {
      await this.agent.interrupt(false);
    }

    this.background.stopped();
    this.subAgents.stopped();
  }

  async closeWithin(wait: number): Promise<void> {
    this.behind.stopAll();

    if (this.turn) {
      const { done } = this.turn;

      void this.stop();
      await within(wait, done);
    }
  }

  noticed(message: SDKMessage): void {
    const isStart = message.type === "system" && message.subtype === "init";

    this.subAgents.noticed(message);
    this.tasks.noticed(message);
    this.tellRead(message);

    if (isStart && this.turn && this.isStopping()) {
      void this.interrupt(this.turn);
    }

    if (isStart && !this.turn && this.wasStopped) {
      void this.agent.interrupt(false);
    } else {
      this.background.noticed(message, this.turn !== undefined);
    }
  }

  finished(result: SDKResultMessage): void {
    const turn = this.turn;

    if (!turn || !ends(result, turn)) {
      return;
    }

    turn.sent.read(readIn(result));

    if (!turn.end) {
      this.finishedFirst(turn, ending(result, turn.interrupted, this.agent.stderr()));
    }

    this.settle(turn);
  }

  lost(): void {
    this.background.ended();
    this.subAgents.stopped();
    this.tasks.lost();

    if (this.turn) {
      clearTimeout(this.turn.overdue);
      this.turn.finish();
    }
  }

  private tellRead(message: SDKMessage): void {
    if (message.type !== "user" || !("isReplay" in message) || !message.uuid) {
      return;
    }

    const read = this.turn?.sent.steeredAs(message.uuid);

    if (read !== undefined) {
      this.sink({ event: "read", data: { message: read } });
    }
  }

  private finishedFirst(turn: Turn, end: Update): void {
    turn.end = end;

    const isCutShort = !turn.interrupted && !isEndOfTurn(end);

    if (isCutShort && turn.sent.hasUnsettled()) {
      turn.takenBack = turn.sent.unread();
      void this.interrupt(turn);
    }
  }

  private async interrupt(turn: Turn): Promise<void> {
    const withdrawn = await this.agent.interrupt(turn.sent.hasSteered());

    turn.sent.withdraw(withdrawn);

    if (turn.sent.isWithdrawn()) {
      turn.end ??= { event: "turnEnded", data: { reason: "cancelled" } };
    }

    this.settle(turn);
  }

  private settle(turn: Turn): void {
    if (this.turn !== turn || !turn.end) {
      return;
    }

    const isWaiting = this.isStopping() && turn.sent.hasUnsettled();

    if (isWaiting) {
      turn.overdue ??= setTimeout(() => this.agent.abandon(NOT_GIVEN_BACK), SETTLE_WAIT_MS);
    } else {
      this.conclude(turn, turn.end);
    }
  }

  private conclude(turn: Turn, end: Update): void {
    const unread = turn.takenBack ?? turn.sent.unread();
    const continues = isEndOfTurn(end) && unread.length > 0;

    if (end.event === "failed") {
      this.agent.stopAsking();
    }

    clearTimeout(turn.overdue);
    this.turn = continues ? newTurn(turn.sent.left()) : undefined;
    this.sink(withUnread(end, unread, continues));
    turn.finish();
  }
}
