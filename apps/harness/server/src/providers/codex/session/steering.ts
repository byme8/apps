import { RequestError } from "../../../protocol";

type Steered = { uuid: string; id: number; isAccepted: boolean; isRead: boolean };

const NOT_NOW = /^(?:no active turn|expected active turn id|cannot steer a )/;

export function noTurn(): RequestError {
  return new RequestError("noTurn", "No turn is running.");
}

export function refusalOf(error: unknown): unknown {
  return error instanceof Error && NOT_NOW.test(error.message) ? noTurn() : error;
}

export class SteeredMessages {
  private messages: Steered[] = [];

  sent(uuid: string, id: number): void {
    this.messages.push({ uuid, id, isAccepted: false, isRead: false });
  }

  accepted(uuid: string): void {
    for (const message of this.messages) {
      message.isAccepted ||= message.uuid === uuid;
    }
  }

  read(uuid: string): number | undefined {
    const message = this.messages.find((sent) => sent.uuid === uuid && !sent.isRead);

    if (message) {
      message.isRead = true;
    }

    return message?.id;
  }

  isRead(uuid: string): boolean {
    return this.messages.some((message) => message.uuid === uuid && message.isRead);
  }

  unread(): number[] {
    return this.waiting().map(({ id }) => id);
  }

  takeOver(earlier: SteeredMessages): void {
    this.messages.push(...earlier.waiting());
  }

  private waiting(): Steered[] {
    return this.messages.filter(({ isAccepted, isRead }) => isAccepted && !isRead);
  }
}
