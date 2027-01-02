import type { Sink } from "../../provider";

export class Behind {
  private readonly parts = new Set<string>();

  constructor(private readonly sink: Sink) {}

  readonly set = (part: string, isWorking: boolean): void => {
    const was = this.parts.size > 0;

    if (isWorking) {
      this.parts.add(part);
    } else {
      this.parts.delete(part);
    }

    const working = this.parts.size > 0;

    if (working !== was) {
      this.sink({ event: "background", data: { working } });
    }
  };

  readonly stopped = (): void => {
    if (this.parts.size > 0) {
      this.sink({ event: "background", data: { working: true } });
    }
  };
}
