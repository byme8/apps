import { logError } from "../../../log";
import type { Act } from "../script/act";
import type { Ending } from "../script/step";
import { Acting } from "./acting";
import type { Pace } from "./pace";
import type { Stage } from "./stage";

type Ended = (ending: Ending) => void;
type Opening = Extract<Act, { do: "tool" | "ask" | "question" }>;

function opens(act: Act): act is Opening {
  return act.do === "tool" || act.do === "ask" || act.do === "question";
}

export class Hand {
  private readonly acting: Acting;
  private queue: Promise<void> = Promise.resolve();
  private done: Act[] = [];

  constructor(
    stage: Stage,
    private readonly changed: () => void,
  ) {
    this.acting = new Acting(stage);
  }

  get acts(): readonly Act[] {
    return this.done;
  }

  forget(): void {
    this.done = [];
  }

  idle(): Promise<void> {
    return this.queue;
  }

  act(act: Act, pace: Pace, ended: Ended): Promise<string | undefined> {
    const record = this.done;

    const refused = this.queue.then(async () => {
      try {
        const { id, ending, refused } = await this.acting.run(act, pace);

        if (refused !== undefined) {
          return refused;
        }

        this.keep(opens(act) && id !== undefined ? { ...act, id } : act, record);

        if (ending) {
          ended(ending);
        }
      } catch (error) {
        if (!pace.isStopped) {
          logError("an act by hand", error);
        }
      }

      return undefined;
    });

    this.queue = refused.then(() => undefined);

    return refused;
  }

  answered(id: string): void {
    this.keep({ do: "await", id }, this.done);
  }

  private keep(act: Act, record: Act[]): void {
    const refers = act.do === "toolDone" || act.do === "withdraw" || act.do === "await";
    const isKnown = !refers || record.some((kept) => "id" in kept && kept.id === act.id);

    if (isKnown) {
      record.push(act);
      this.changed();
    }
  }
}
