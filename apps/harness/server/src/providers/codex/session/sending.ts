import type { Message } from "../../provider";
import type { Link } from "../link/link";
import { anything, turnStarted } from "../link/types";
import type { Options } from "../options/options";

export type SendingDesk = {
  link: () => Link;
  thread: () => string;
  choices: () => Options | undefined;
  beside: () => object;
  inputOf: (message: Message) => Promise<object[]>;
};

export class Sending {
  constructor(private readonly desk: SendingDesk) {}

  async start(message: Message): Promise<string> {
    const { beside, choices } = this.desk;
    const given = await this.given(message);
    const params = { ...given, ...beside(), ...choices()?.forTurn() };
    const { turn } = await this.desk.link().request("turn/start", params, turnStarted);

    return turn.id;
  }

  async steer(expectedTurnId: string, message: Message): Promise<void> {
    const params = { ...(await this.given(message)), expectedTurnId };

    await this.desk.link().request("turn/steer", params, anything);
  }

  async compact({ context }: Message): Promise<void> {
    const threadId = this.desk.thread();
    const link = this.desk.link();

    if (context) {
      const content = [{ type: "input_text", text: context }];
      const items = [{ type: "message", role: "user", content }];

      await link.request("thread/inject_items", { threadId, items }, anything);
    }

    await link.request("thread/compact/start", { threadId }, anything);
  }

  private async given(message: Message) {
    return {
      threadId: this.desk.thread(),
      clientUserMessageId: message.uuid,
      input: await this.desk.inputOf(message),
    };
  }
}
