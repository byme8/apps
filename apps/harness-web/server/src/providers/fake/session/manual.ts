import { RequestError } from "../../../protocol";
import type { Manual } from "../../provider";
import type { Library } from "../library";
import { readSpeed } from "../message";
import type { Act } from "../script/act";
import { readAct } from "../script/read";
import { Pace } from "./pace";
import type { FakeSession } from "./session";

function endsTurnOnly(act: Act): boolean {
  return act.do === "end" || (act.do === "fail" && !act.failure.sessionEnded);
}

function isAboutPage(act: Act): boolean {
  return act.do === "page" || act.do === "changeFile";
}

export class ByHand implements Manual {
  constructor(
    private readonly session: FakeSession,
    private readonly library: Library,
  ) {}

  async act(value: Record<string, unknown>, speed: string): Promise<void> {
    const { session } = this;
    const act = readAct(value);

    session.requireLiving();
    session.steering.readAll();

    if (session.playing) {
      this.actWhilePlaying(act);

      return;
    }

    const { turn, signal } = session;

    if (!turn && endsTurnOnly(act)) {
      throw new RequestError("badRequest", "No turn is running.");
    }

    const pace = new Pace({ speed: readSpeed(speed) }, { signal, owner: signal });

    const refusal = session.hand.act(act, pace, (ending) => (turn ?? session).end(ending));
    const refused = isAboutPage(act) ? await refusal : undefined;

    if (refused !== undefined) {
      throw new RequestError("badRequest", refused);
    }
  }

  play(name: string, speed: string, hold: number | undefined): void {
    const { session } = this;
    const scenario = this.library.find(name);

    session.requireLiving();

    if (!scenario) {
      throw new RequestError("badRequest", `There is no scenario ${name}.`);
    }

    if (session.playing) {
      throw new RequestError("badRequest", "A scenario is already playing.");
    }

    session.play({ scenario, speed: readSpeed(speed), hold }, session.turn === undefined);
  }

  playback(control: string): void {
    const { playing } = this.session;

    switch (control) {
      case "next":
        playing?.pace.stepOnce();
        break;
      case "continue":
        playing?.pace.goOn();
        break;
      case "takeOver":
        void this.takeOver();
        break;
      default:
        throw new RequestError("badRequest", "The control is not known.");
    }
  }

  save(name: string, about: string): void {
    this.library.save(name, about, this.session.hand.acts);
    this.session.tell();
  }

  private actWhilePlaying(act: Act): void {
    if (act.do !== "withdraw") {
      throw new RequestError("badRequest", "A scenario is playing.");
    }

    this.session.stage.work.withdraw(act.id);
  }

  private async takeOver(): Promise<void> {
    const { session } = this;
    const { playing } = session;

    session.playing = undefined;
    await playing?.leaveTo(session.stage.work);
    session.tell();
  }
}
