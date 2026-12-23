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
import { Hand } from "./hand";
import { heardEnding, heardOption, manualState } from "./heard";
import { ByHand } from "./manual";
import { Pace } from "./pace";
import { Player } from "./player";
import { Playing } from "./playing";
import { type Place, Stage } from "./stage";
import { Steering } from "./steering";
import { Turn } from "./turn";

const DONE: Ending = { event: "turnEnded", data: { reason: "endTurn" } };

export class FakeSession implements Session {
  readonly manual: Manual | undefined;
  readonly stage: Stage;
  readonly hand: Hand;
  readonly steering: Steering;
  turn: Turn | undefined;
  playing: Playing | undefined;
  read: string[] = [];
  private readonly living = new AbortController();
  private readonly opening: Opening;
  private readonly answering: Answering;

  constructor(
    place: Place,
    private readonly library: Library,
    private readonly hasConsole: boolean,
  ) {
    this.stage = new Stage(place, () => this.tell());
    this.hand = new Hand(this.stage, () => this.tell());
    this.steering = new Steering(this.stage);
    this.opening = new Opening(this.stage, place.id);
    this.answering = new Answering(this.stage, this.hand, (what) => this.tell(what));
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
    const { text, images } = message;

    this.requireLiving();

    if (!this.turn) {
      throw new RequestError("noTurn", "No turn is running.");
    }

    this.steering.add(message);
    this.tell({ kind: "message", text, images: images.length, steered: true });
  }

  prompt(message: Message): void {
    this.requireLiving();

    if (this.turn) {
      throw new RequestError("badRequest", "A turn is already running.");
    }

    this.begin(message, false);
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

    if (turn) {
      this.tell({ kind: "stop" });
      turn.cancel();
      await turn.done;
    }
  }

  async close(): Promise<void> {
    this.living.abort();
    await this.interrupt();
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
      this.stage.work.forget(this.living.signal);
    }

    this.stage.keeping.replied();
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

  private begin(message: Message, isSteered: boolean): void {
    const { text, images } = message;
    const kit = { library: this.library, hasConsole: this.hasConsole };

    this.openTurn();

    this.tell(
      isSteered ? undefined : { kind: "message", text, images: images.length, steered: false },
    );

    const order = this.opening.hear(message, isSteered, kit);

    if (order === "cleared") {
      this.turn?.end(DONE);
    } else if (order) {
      this.play(order, true);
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

  private closeTurn(turn: Turn, ending: Ending): void {
    const isCancelled = turn.signal.aborted;
    const { signal } = this.living;

    this.turn = undefined;
    this.playing = undefined;
    turn.close();
    this.stage.work.forget(turn.signal);

    const settled = this.steering.settle(ending);

    this.end(settled);

    if (!isCancelled && turn.later.length > 0 && !signal.aborted) {
      const pace = new Pace({ speed: turn.speed }, { signal, owner: signal });

      void new Player(this.stage, pace, this.steering).performLater(turn.later);
    }

    const late = settled.event === "turnEnded" && settled.data.continues;
    const next = late ? this.steering.takeLate() : undefined;

    if (next && !signal.aborted) {
      this.begin(next, true);
    }
  }
}
