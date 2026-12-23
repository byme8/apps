import { randomUUID } from "node:crypto";

import type { Sink } from "../../provider";
import type { Line, Store } from "../store";

const TYPED_ELSEWHERE = "A message that was typed in a terminal.";

export class Recording {
  private last: string | undefined;
  private isForgotten = false;
  private isContinuedElsewhere = false;

  constructor(
    private readonly store: Store,
    private id: string,
    private readonly sink: Sink,
  ) {}

  get mark(): string | undefined {
    return this.last;
  }

  resumed(mark: string): void {
    this.last = mark;
  }

  heard(uuid: string, said: string): void {
    this.keep({ uuid, said });
  }

  replied(): void {
    if (this.isForgotten) {
      return;
    }

    const uuid = randomUUID();

    this.keep({ uuid });
    this.last = uuid;
    this.sink({ event: "mark", data: { mark: uuid } });

    if (this.isContinuedElsewhere) {
      this.isContinuedElsewhere = false;
      this.keep({ uuid: randomUUID(), said: TYPED_ELSEWHERE });
    }
  }

  continueElsewhere(): void {
    this.isContinuedElsewhere = true;
  }

  switchTo(id: string): void {
    this.id = id;
    this.last = undefined;
    this.isForgotten = false;
  }

  discard(): void {
    this.isForgotten = true;
    this.store.remove(this.id);
  }

  private keep(line: Line): void {
    if (!this.isForgotten) {
      this.store.append(this.id, line);
    }
  }
}
