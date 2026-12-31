import type { Happening, RunEvent } from "./types";

const EVERY_MS = 100;

const wellFormed = (event: RunEvent) =>
  Object.fromEntries(
    Object.entries(event).map(([name, value]) => [
      name,
      typeof value === "string" ? value.toWellFormed() : value,
    ]),
  ) as RunEvent;

export class EventGroups {
  private waiting: RunEvent[] = [];
  private readonly lines = new Map<number, number>();
  private timer: NodeJS.Timeout | undefined;

  constructor(private readonly send: (events: RunEvent[]) => void) {}

  add(happening: Happening): void {
    const event = wellFormed({ at: Date.now(), ...happening });

    this.timer ??= setTimeout(() => this.flush(), EVERY_MS);

    if (event.type === "command.line") {
      const earlier = this.lines.get(event.command);

      if (earlier !== undefined) {
        this.waiting[earlier] = event;

        return;
      }

      this.lines.set(event.command, this.waiting.length);
    }

    this.waiting.push(event);
  }

  flush(): void {
    clearTimeout(this.timer);
    this.timer = undefined;

    const events = this.waiting;

    this.waiting = [];
    this.lines.clear();

    if (events.length > 0) {
      this.send(events);
    }
  }
}
