import type { Happening } from "./types";

const UNFINISHED = "the run ended";

export interface StepRecord {
  step: number;
  parent: number;
  name: string;
  began: number;
  ms?: number;
  ok?: boolean;
}

export class Story {
  readonly steps: StepRecord[] = [];
  readonly logs: string[] = [];

  take(event: Happening): void {
    if (event.type === "step.start") {
      const { step, parent, name } = event;

      this.steps.push({ step, parent, name, began: Date.now() });
    } else if (event.type === "step.end") {
      const known = this.steps.find(({ step }) => step === event.step);

      if (known) {
        known.ms = event.ms;

        if (event.error !== UNFINISHED) {
          known.ok = event.ok;
        }
      }
    } else if (event.type === "log") {
      this.logs.push(event.text);
    }
  }

  leftOpen(): Happening[] {
    return this.steps
      .filter(({ ok }) => ok === undefined)
      .reverse()
      .map(({ step, began }) => ({
        type: "step.end",
        step,
        ok: false,
        ms: Date.now() - began,
        error: UNFINISHED,
      }));
  }
}
