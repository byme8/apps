import type { Message } from "../../provider";
import type { Ending } from "../script/step";
import type { Stage } from "./stage";

const LATE = /^late\b/i;
const DROP = /^drop\b/i;

type Fate = "read" | "late" | "drop";
type Waiting = { message: Message; fate: Fate };

function fateOf(text: string): Fate {
  const trimmed = text.trim();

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
    this.waiting.push({ message, fate: fateOf(message.text) });
  }

  readAll(): void {
    const read = this.waiting.filter(({ fate }) => fate === "read");

    this.waiting = this.waiting.filter(({ fate }) => fate !== "read");

    for (const { message } of read) {
      this.stage.keeping.heard(message.uuid, message.text);

      this.stage.sink({
        event: "text",
        data: { messageId: this.stage.nextId(), text: `I read your message: ${message.text}` },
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

    const continues =
      ending.data.reason === "endTurn" && this.waiting.some(({ fate }) => fate === "late");

    if (!continues) {
      this.waiting = [];
    }

    return {
      event: "turnEnded",
      data: { ...ending.data, unread, ...(continues ? { continues } : {}) },
    };
  }

  takeLate(): Message | undefined {
    const at = this.waiting.findIndex(({ fate }) => fate === "late");

    if (at < 0) {
      return undefined;
    }

    const [taken] = this.waiting.splice(at, 1);

    return taken?.message;
  }
}
