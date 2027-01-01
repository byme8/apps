import type { CodexRoom } from "./room";

export class PlayedChild {
  private readonly room: CodexRoom;
  private readonly parent: PlayedChild | undefined;

  constructor(
    from: CodexRoom | PlayedChild,
    readonly id: string,
    readonly name: string,
  ) {
    this.parent = from instanceof PlayedChild ? from : undefined;
    this.room = from instanceof PlayedChild ? from.room : from;
  }

  tell(method: string, params: object = {}): void {
    this.room.codex.tell(method, { threadId: this.id, ...params });
  }

  item(item: object, isDone = true): void {
    this.tell(isDone ? "item/completed" : "item/started", { item });
  }

  spawned(): void {
    const item = {
      type: "subAgentActivity",
      id: `spawn-${this.id}`,
      kind: "started",
      agentThreadId: this.id,
      agentPath: `/root/${this.name}`,
    };

    if (this.parent) {
      this.parent.item(item);
    } else {
      this.room.codex.item(item);
    }
  }

  begins(turn = `turn-of-${this.id}`): void {
    this.tell("turn/started", { turn: { id: turn } });
  }

  ends(status: "completed" | "interrupted" | "failed" = "completed"): void {
    this.tell("turn/completed", { turn: { id: `turn-of-${this.id}`, status } });
  }
}

export function startChild(from: CodexRoom | PlayedChild, id: string, name: string): PlayedChild {
  const child = new PlayedChild(from, id, name);

  child.spawned();
  child.begins();

  return child;
}
