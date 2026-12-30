import type { Message } from "../../provider";
import type { Ending } from "../script/step";
import { unwrapped } from "../talk/from-agent";
import type { Stage } from "./stage";

const LATE = /^late\b/i;
const DROP = /^drop\b/i;

type Fate = "read" | "late" | "drop";
type Waiting = { message: Message; fate: Fate };

function isGoneOnWith({ message, fate }: Waiting): boolean {
  const isFramed = unwrapped(message.text) !== message.text;

  return fate === "late" || (fate === "read" && isFramed);
}

function fateOf(text: string): Fate {
  const trimmed = unwrapped(text).trim();

  if (LATE.test(trimmed)) {
    return "late";
  }

  return DROP.test(trimmed) ? "drop" : "read";
}

export function withoutLate(text: string): string {
  return text.trim().replace(LATE, "").trim();
}

export class Steering {
  private waiting: Waiting[] = [];

  constructor(private readonly stage: Stage) {}

  add(message: Message): void {
    this.stage.heardFrom(message.text);
    this.waiting.push({ message, fate: fateOf(message.text) });
  }

  readAll(): void {
    const read = this.waiting.filter(({ fate }) => fate === "read");

    this.waiting = this.waiting.filter(({ fate }) => fate !== "read");

    for (const { message } of read) {
      this.stage.keeping.heard(message.uuid, message.text, message.context);
      this.tellRead(message);

      this.stage.sink({
        event: "text",
        data: {
          messageId: this.stage.nextId(),
          text: `I read your message: ${unwrapped(message.text)}`,
        },
      });
    }
  }

  settle(ending: Ending): Ending {
    const unread = this.waiting.map(({ message }) => message.id);

    if (ending.event === "failed") {
      this.waiting = [];

      return ending.data.sessionEnded ? ending : { ...ending, data: { ...ending.data, unread } };
    }

    if (unread.length === 0) {
      return ending;
    }

    const continues = ending.data.reason === "endTurn" && this.waiting.some(isGoneOnWith);

    if (!continues) {
      this.waiting = [];
    }

    return {
      event: "turnEnded",
      data: { ...ending.data, unread, ...(continues ? { continues } : {}) },
    };
  }

  takeLate(): Message | undefined {
    const at = this.waiting.findIndex(isGoneOnWith);

    if (at < 0) {
      return undefined;
    }

    const [taken] = this.waiting.splice(at, 1);

    if (taken) {
      this.tellRead(taken.message);
    }

    return taken?.message;
  }

  private tellRead({ id }: Message): void {
    this.stage.sink({ event: "read", data: { message: id } });
  }
}
