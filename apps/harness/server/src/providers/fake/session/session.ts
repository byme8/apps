import {
  type Answer,
  type Heard,
  type OptionValue,
  RequestError,
  type SessionOption,
} from "../../../protocol";
import type { Compared } from "../../compare";
import type { Manual, Message, Session } from "../../provider";
import { Opening } from "../keeping/opening";
import type { Library } from "../library";
import type { Order } from "../message";
import type { Ending } from "../script/step";
import type { Line } from "../store";
import { Answering } from "../talk/answering";
import { Hearing } from "../talk/hearing";
import { Hand } from "./hand";
import { heardEnding, heardOption, manualState } from "./heard";
import { ByHand } from "./manual";
import { Pace } from "./pace";
import { Player } from "./player";
import { Playing } from "./playing";
import { type Place, Stage } from "./stage";
import { Steering } from "./steering";
import { DONE, Turn } from "./turn";

export class FakeSession implements Session {
  readonly manual: Manual | undefined;
  readonly stage: Stage;
  readonly hand: Hand;
  readonly steering: Steering;
  turn: Turn | undefined;
  playing: Playing | undefined;
  read: string[] = [];
  private readonly living = new AbortController();
  private behind = new AbortController();
  private readonly opening: Opening;
  private readonly answering: Answering;
  private readonly hearing: Hearing;

  constructor(place: Place, library: Library, hasConsole: boolean) {
    this.stage = new Stage(place, () => this.tell(), this.living.signal);
    this.hand = new Hand(this.stage, () => this.tell());
    this.steering = new Steering(this.stage);
    this.opening = new Opening(this.stage, place.id);
    this.answering = new Answering(this.stage, this.hand, (what) => this.tell(what));
    this.hearing = new Hearing(this, this.opening, { library, hasConsole });
    this.manual = hasConsole ? new ByHand(this, library) : undefined;
  }

  get id(): string {
    return this.opening.id;
  }

  get mark(): string | undefined {
    return this.stage.keeping.mark;
  }

  get signal(): AbortSignal {
    return this.turn?.signal ?? this.living.signal;
  }

  options(): SessionOption[] {
    return this.stage.options.list();
  }

  start(lines?: Line[], found?: Compared): void {
    this.read = found?.read ?? [];
    this.opening.start(lines, found?.mark);
  }

  steer(message: Message): void {
    this.hearing.steer(message);
  }

  prompt(message: Message): void {
    this.hearing.prompt(message);
    this.stage.subAgents.forgetEnded();
    this.stage.shells.forgetEnded();
  }

  answer(request: number, choice: string): void {
    this.answering.answer(request, choice);
  }

  reply(request: number, answers: Answer[] | null): void {
    this.answering.reply(request, answers);
  }

  async setOption(option: string, value: OptionValue): Promise<SessionOption[]> {
    this.requireLiving();
    this.stage.options.set(option, value);

    const options = this.options();

    this.tell(heardOption(options, option, value));

    return options;
  }

  async interrupt(): Promise<void> {
    const { turn } = this;

    this.stage.work.withdrawAll(this.living.signal);
    this.stopBehind();

    if (turn) {
      this.tell({ kind: "stop" });
      turn.cancel();
      await turn.done;
    }
  }

  async stopTask(task: string): Promise<void> {
    this.stage.shells.stop(task);
  }

  async close(): Promise<void> {
    this.living.abort();
    await this.interrupt();
    this.stage.shells.close();
    await this.stage.pages.remove();
  }

  requireLiving(): void {
    if (this.living.signal.aborted) {
      throw new RequestError("unknownThread", "The session has ended.");
    }
  }

  openTurn(): Turn {
    const turn = new Turn();

    this.turn = turn;
    this.hand.forget();
    this.stage.options.turnStarted();
    turn.done = turn.ended.then((ending) => this.closeTurn(turn, ending));

    return turn;
  }

  play(order: Order, isOwn: boolean): void {
    const turn = this.turn ?? this.openTurn();

    void this.playIn(turn, order, isOwn);
  }

  end(ending: Ending): void {
    if (ending.event === "failed") {
      this.stage.work.withdrawAll(this.living.signal);
    }

    if (ending.event === "failed" && ending.data.sessionEnded) {
      this.living.abort();
      this.stopBehind();
      this.stage.shells.close();
      this.stage.work.forget(this.living.signal);
    }

    this.stage.keeping.replied();

    if (ending.event === "turnEnded") {
      this.stage.sendUsage();
    }

    this.stage.sink(ending);
    this.opening.sendTitle();
    this.tell(heardEnding(ending));
  }

  tell(what?: Heard): void {
    if (this.manual) {
      const state = manualState({
        inTurn: this.turn !== undefined,
        playing: this.playing,
        isLiving: !this.living.signal.aborted,
        canSave: this.hand.acts.length > 0,
        work: this.stage.work,
      });

      this.stage.sink({ event: "heard", data: { ...(what ? { what } : {}), state } });
    }
  }

  private async playIn(turn: Turn, order: Order, isOwn: boolean): Promise<void> {
    const playing = new Playing(order, turn.signal, () => this.tell());
    const player = new Player(this.stage, playing.pace, this.steering);

    this.playing = playing;
    this.tell();
    await this.hand.idle();

    const ending = await playing.endingOf(player);

    if (this.playing !== playing) {
      return;
    }

    this.playing = undefined;
    turn.speed = order.speed;
    turn.later.push(...player.later);

    if (ending || isOwn) {
      turn.end(ending ?? DONE);
    } else {
      this.tell();
    }
  }

  private stopBehind(): void {
    const { signal } = this.behind;

    this.behind.abort();
    this.behind = new AbortController();
    this.stage.work.forget(signal);
    this.stage.stoppedBehind();
    this.stage.subAgents.stopAll();
  }

  private closeTurn(turn: Turn, ending: Ending): void {
    const isCancelled = turn.signal.aborted;
    const { signal } = this.living;

    this.turn = undefined;
    this.playing = undefined;

    if (this.stage.options.turnEnded()) {
      this.stage.sendOptions();
    }

    turn.close();
    this.stage.work.forget(turn.signal);

    const settled = this.steering.settle(ending);

    this.end(settled);

    if (!isCancelled && turn.later.length > 0 && !signal.aborted) {
      const life = { signal: this.behind.signal, owner: signal };
      const pace = new Pace({ speed: turn.speed }, life);

      void new Player(this.stage, pace, this.steering).performLater(turn.later);
    }

    const late = settled.event === "turnEnded" && settled.data.continues;
    const next = late ? this.steering.takeLate() : undefined;

    if (next && !signal.aborted) {
      this.hearing.begin(next, true);
    }
  }
}
