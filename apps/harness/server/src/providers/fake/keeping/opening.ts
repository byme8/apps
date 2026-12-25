import type { Message } from "../../provider";
import type { Order } from "../message";
import type { Stage } from "../session/stage";
import { withoutLate } from "../session/steering";
import { type Line, newSessionId } from "../store";
import { isClear, orderFor } from "../talk/order";
import type { Talk } from "../talk/order";
import { Titling } from "../talk/title";
import { firstSaid, lastContext } from "./history";

export type Reaction = Order | "cleared" | undefined;

export class Opening {
  private readonly titling = new Titling();
  private current: string;

  constructor(
    private readonly stage: Stage,
    id: string,
  ) {
    this.current = id;
  }

  get id(): string {
    return this.current;
  }

  start(lines: Line[] | undefined, mark: string | undefined): void {
    if (mark !== undefined) {
      this.stage.keeping.resumed(mark, lastContext(lines ?? []));
    }

    const first = firstSaid(lines ?? []);

    if (first !== undefined) {
      this.titling.noteFirst(first);
    }

    this.stage.sink({ event: "commands", data: this.stage.commands.list() });

    if (lines) {
      this.sendTitle();
      this.stage.sendOptions();
    }
  }

  sendTitle(): void {
    const title = this.titling.due();

    if (title !== undefined) {
      this.stage.sink({ event: "title", data: { title } });
    }
  }

  hear(message: Message, isSteered: boolean, kit: Omit<Talk, "stage">): Reaction {
    const said = isSteered ? withoutLate(message.text) : message.text;

    if (isClear(said) && this.stage.persona.knowsClear) {
      this.clear();
      this.stage.keeping.heard(message.uuid, message.text);

      return "cleared";
    }

    this.stage.keeping.heard(message.uuid, message.text, message.context);
    this.titling.noteFirst(message.text);

    return orderFor({ ...message, text: said }, { ...kit, stage: this.stage });
  }

  private clear(): void {
    this.current = newSessionId();
    this.stage.keeping.switchTo(this.current);
    this.titling.reset();
    this.stage.sink({ event: "session", data: { session: this.current } });
  }
}
