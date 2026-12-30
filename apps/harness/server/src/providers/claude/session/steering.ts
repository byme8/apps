type Fate = "sent" | "read" | "withdrawn";
type Sent = { uuid: string; id: number; isSteered: boolean; fate: Fate };

export class SentMessages {
  private constructor(private readonly messages: Sent[]) {}

  static prompt(uuid: string, id: number): SentMessages {
    return new SentMessages([{ uuid, id, isSteered: false, fate: "sent" }]);
  }

  steered(uuid: string, id: number): void {
    this.messages.push({ uuid, id, isSteered: true, fate: "sent" });
  }

  hasAnyOf(uuids: string[]): boolean {
    return this.messages.some(({ uuid }) => uuids.includes(uuid));
  }

  steeredAs(uuid: string): number | undefined {
    return this.messages.find((message) => message.isSteered && message.uuid === uuid)?.id;
  }

  hasSteered(): boolean {
    return this.messages.some(({ isSteered }) => isSteered);
  }

  hasUnsettled(): boolean {
    return this.messages.some(({ isSteered, fate }) => isSteered && fate === "sent");
  }

  isWithdrawn(): boolean {
    return this.messages.every(({ fate }) => fate === "withdrawn");
  }

  read(uuids: string[] | undefined): void {
    this.settle("read", uuids ?? this.messages.map(({ uuid }) => uuid));
  }

  withdraw(uuids: string[]): void {
    this.settle("withdrawn", uuids);
  }

  unread(): number[] {
    return this.unreadMessages().map(({ id }) => id);
  }

  left(): SentMessages {
    return new SentMessages(this.unreadMessages());
  }

  private unreadMessages(): Sent[] {
    return this.messages.filter(({ isSteered, fate }) => isSteered && fate !== "read");
  }

  private settle(fate: Fate, uuids: string[]): void {
    for (const message of this.messages) {
      if (message.fate === "sent" && uuids.includes(message.uuid)) {
        message.fate = fate;
      }
    }
  }
}
