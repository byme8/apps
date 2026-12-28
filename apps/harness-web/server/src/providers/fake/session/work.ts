import type { OpenRequest, OpenTool, ToolContent } from "../../../protocol";
import type { Card } from "../script/step";
import type { Pace } from "./pace";

type Life = Pick<Pace, "signal" | "owner">;
type Started = { id: string; card: Card; life: Life };

export type AskedRequest = {
  id: string;
  request: number;
  title: string;
  asked: string;
  life: Life;
  withdraw: () => void;
};

function outputOf(content: ToolContent[]): string {
  return content.flatMap(({ kind, value }) => (kind === "text" ? [value] : [])).join("\n");
}

function belongs({ signal, owner }: Life, to: AbortSignal): boolean {
  return signal === to || owner === to;
}

export class Work {
  private readonly tools = new Map<string, Started & { isLeft: boolean }>();
  private readonly requests = new Map<string, AskedRequest>();

  constructor(private readonly changed: () => void) {}

  started(tool: Started): void {
    this.tools.set(tool.id, { ...tool, isLeft: false });
  }

  finished(id: string): void {
    const tool = this.tools.get(id);

    this.tools.delete(id);

    if (tool?.isLeft) {
      this.changed();
    }
  }

  leave(id: string): void {
    const tool = this.tools.get(id);

    if (tool) {
      tool.isLeft = true;
      this.changed();
    }
  }

  leaveAll(of: AbortSignal): void {
    for (const { id, life } of this.tools.values()) {
      if (belongs(life, of)) {
        this.leave(id);
      }
    }
  }

  cardOf(id: string): Card | undefined {
    return this.tools.get(id)?.card;
  }

  opened(request: AskedRequest): void {
    this.requests.set(request.id, request);
    this.changed();
  }

  closed(id: string): void {
    if (this.requests.delete(id)) {
      this.changed();
    }
  }

  asked(request: number): AskedRequest | undefined {
    return [...this.requests.values()].find((open) => open.request === request);
  }

  withdraw(id: string): void {
    this.requests.get(id)?.withdraw();
  }

  withdrawAll(of: AbortSignal): void {
    for (const { life, withdraw } of [...this.requests.values()]) {
      if (belongs(life, of)) {
        withdraw();
      }
    }
  }

  forget(of: AbortSignal): void {
    for (const { id, life } of [...this.tools.values(), ...this.requests.values()]) {
      if (belongs(life, of)) {
        this.tools.delete(id);
        this.requests.delete(id);
      }
    }
  }

  openTools(): OpenTool[] {
    const left = [...this.tools.values()].filter(({ isLeft }) => isLeft);

    return left.map(({ id, card }) => ({ id, title: card.title, output: outputOf(card.after) }));
  }

  openRequests(): OpenRequest[] {
    return [...this.requests.values()].map(({ id, title, asked }) => ({ id, title, asked }));
  }
}
