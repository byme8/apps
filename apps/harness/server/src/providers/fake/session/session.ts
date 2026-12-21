import { logError } from "../../../log";
import {
  type Answer,
  type Heard,
  type ManualState,
  type OptionValue,
  RequestError,
  type SessionOption,
} from "../../../protocol";
import { answerText } from "../../checks";
import type { Manual, Session } from "../../provider";
import type { Library } from "../library";
import { type Order, helpOrder, readMessage } from "../message";
import type { Ending } from "../script/step";
import { Hand } from "./hand";
import { heardEnding, heardOption } from "./heard";
import { ByHand } from "./manual";
import { Pace } from "./pace";
import { Player } from "./player";
import { Playing } from "./playing";
import { type Place, Stage } from "./stage";
import { Turn } from "./turn";

const DONE: Ending = { event: "turnEnded", data: { reason: "endTurn" } };

export class FakeSession implements Session {
  readonly id: string;
  readonly manual: Manual | undefined;
  readonly stage: Stage;
  readonly hand: Hand;
  turn: Turn | undefined;
  playing: Playing | undefined;
  private readonly living = new AbortController();

  constructor(
    place: Place,
    private readonly library: Library,
    hasConsole: boolean,
  ) {
    this.id = place.id;
    this.stage = new Stage(place, () => this.tell());
    this.hand = new Hand(this.stage, () => this.tell());
    this.manual = hasConsole ? new ByHand(this, library) : undefined;
  }

  get signal(): AbortSignal {
    return this.turn?.signal ?? this.living.signal;
  }

  options(): SessionOption[] {
    return this.stage.options.list();
  }

  prompt(text: string): void {
    this.requireLiving();

    if (this.turn) {
      throw new RequestError("badRequest", "A turn is already running.");
    }

    const order = readMessage(text, this.library);

    this.openTurn();
    this.tell({ kind: "message", text });

    if (order) {
      this.play(order, true);
    } else if (!this.manual) {
      this.play(helpOrder(this.library), true);
    }
  }

  answer(request: number, choice: string): void {
    const { requests, work } = this.stage;
    const asked = work.asked(request);
    const offered = requests.permissions.keptFor(request) ?? [];

    requests.answer(request, choice);

    if (asked) {
      const name = offered.find(({ id }) => id === choice)?.name ?? choice;

      this.hand.answered(asked.id);
      this.tell({ kind: "answer", asked: asked.asked, choice: name });
    }
  }

  reply(request: number, answers: Answer[] | null): void {
    const asked = this.stage.work.asked(request);

    this.stage.requests.reply(request, answers);

    if (asked) {
      const texts = answers && answers.map(answerText);

      this.hand.answered(asked.id);
      this.tell({ kind: "reply", asked: asked.asked, answers: texts });
    }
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

    this.stage.sink(ending);
    this.tell(heardEnding(ending));
  }

  tell(what?: Heard): void {
    if (this.manual) {
      this.stage.sink({ event: "heard", data: { ...(what ? { what } : {}), state: this.state() } });
    }
  }

  private state(): ManualState {
    const { turn, playing, living } = this;

    return {
      inTurn: turn !== undefined,
      ...(playing ? { scenario: playing.name } : {}),
      paused: playing?.pace.isHeld ?? false,
      living: !living.signal.aborted,
      canSave: this.hand.acts.length > 0,
      tools: this.stage.work.openTools(),
      requests: this.stage.work.openRequests(),
    };
  }

  private async playIn(turn: Turn, order: Order, isOwn: boolean): Promise<void> {
    const playing = new Playing(order, turn.signal, () => this.tell());
    const player = new Player(this.stage, playing.pace);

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

    this.turn = undefined;
    this.playing = undefined;
    turn.close();
    this.stage.work.forget(turn.signal);
    this.end(ending);

    if (!isCancelled && turn.later.length > 0 && !this.living.signal.aborted) {
      void this.goOn(turn);
    }
  }

  private async goOn({ speed, later }: Turn): Promise<void> {
    const { signal } = this.living;

    try {
      await new Player(this.stage, new Pace({ speed }, { signal, owner: signal })).perform(later);
    } catch (error) {
      if (!signal.aborted) {
        logError("work after a turn", error);
      }
    }
  }
}
