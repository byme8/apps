import { RequestError } from "../../../protocol";
import type { Message } from "../../provider";
import type { Opening } from "../keeping/opening";
import type { Library } from "../library";
import type { FakeSession } from "../session/session";
import { DONE } from "../session/turn";

type Kit = { library: Library; hasConsole: boolean };

export class Hearing {
  constructor(
    private readonly session: FakeSession,
    private readonly opening: Opening,
    private readonly kit: Kit,
  ) {}

  steer(message: Message): void {
    const { text, images } = message;

    this.session.requireLiving();

    if (!this.session.turn) {
      throw new RequestError("noTurn", "No turn is running.");
    }

    this.session.steering.add(message);
    this.session.tell({ kind: "message", text, images: images.length, steered: true });
  }

  prompt(message: Message): void {
    this.session.requireLiving();

    if (this.session.turn) {
      throw new RequestError("badRequest", "A turn is already running.");
    }

    this.begin(message, false);
  }

  begin(message: Message, isSteered: boolean): void {
    const { text, images } = message;

    this.session.openTurn();

    this.session.tell(
      isSteered ? undefined : { kind: "message", text, images: images.length, steered: false },
    );

    const order = this.opening.hear(message, isSteered, this.kit);

    if (order === "cleared") {
      this.session.turn?.end(DONE);
    } else if (order) {
      this.session.play(order, true);
    }
  }
}
