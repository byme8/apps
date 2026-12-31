import type { Message } from "../../provider";
import type { Order } from "../message";
import type { Stage } from "../session/stage";
import { withoutLate } from "../session/steering";
import { type Line, newSessionId } from "../store";
import { isClear, orderFor, saying } from "../talk/order";
import type { Talk } from "../talk/order";
import { isReport, senderOf, unwrapped } from "../talk/from-agent";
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
      this.titling.noteFirst(unwrapped(first));
    }

    const framed = lines?.findLast(({ said }) => said && senderOf(said) !== undefined);

    this.stage.heardFrom(framed?.said ?? "");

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
    const body = unwrapped(message.text);
    const spoken = isSteered ? withoutLate(body) : body;
    const isFramed = body !== message.text;

    this.stage.heardFrom(message.text);

    if (!isFramed && isClear(spoken) && this.stage.persona.knowsClear) {
      this.clear();
      this.stage.keeping.heard(message.uuid, message.text);

      return "cleared";
    }

    this.stage.keeping.heard(message.uuid, message.text, message.context);
    this.titling.noteFirst(unwrapped(message.text));

    if (isReport(message.text)) {
      return saying([`The run has ended: ${spoken}`]);
    }

    return orderFor({ ...message, text: spoken }, { ...kit, stage: this.stage });
  }

  private clear(): void {
    this.current = newSessionId();
    this.stage.keeping.switchTo(this.current);
    this.titling.reset();
    this.stage.sink({ event: "session", data: { session: this.current } });
  }
}
