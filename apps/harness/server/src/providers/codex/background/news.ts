import { logError } from "../../../log";
import type { Ask } from "../../../protocol";
import { type Ending, named, written } from "./told";

type Desk = {
  ask: Ask;
  inTurn: () => boolean;
  gathers: (isWorking: boolean) => void;
};

type Kept = { ending: Ending; responses: number };
type Ended = { run?: string; name: string; report: string };
type Carried = { text: string | undefined; runs: string[] };

const GATHER_MS = 1_000;
const RESPONSES_TO_HEAR = 2;

const ABOUT =
  "Harness, the app the user works in, tells you this, not the user. Since your last turn:";

export class News {
  private kept: Kept[] = [];
  private carried: Kept[] = [];
  private isHeld = false;
  private gathering: NodeJS.Timeout | undefined;

  constructor(private readonly desk: Desk) {}

  add(ending: Ending): void {
    this.kept.push({ ending, responses: 0 });
    this.gather();
  }

  responded(): void {
    this.carried = [];

    for (const news of this.kept) {
      news.responses += 1;
    }

    this.kept = this.kept.filter(({ ending, responses }) => {
      return !ending.isHeard || responses < RESPONSES_TO_HEAR;
    });
  }

  carry(): Carried {
    this.stopGathering();
    this.isHeld = false;
    this.carried = this.kept;
    this.kept = [];

    if (this.carried.length === 0) {
      return { text: undefined, runs: [] };
    }

    return {
      text: `<background_work>\n${ABOUT}\n\n${this.text(this.carried)}\n</background_work>`,
      runs: this.carried.flatMap(({ ending }) => ending.run?.run ?? []),
    };
  }

  notCarried(): void {
    this.kept = [...this.carried, ...this.kept];
    this.carried = [];
  }

  rested(isWhole: boolean): void {
    if (isWhole) {
      this.gather();
    } else {
      this.hold();
    }
  }

  hold(): void {
    this.isHeld = true;
    this.stopGathering();
  }

  private gather(): void {
    if (!this.isHeld && !this.gathering && this.due().some(({ ending }) => ending.wakes)) {
      this.gathering = setTimeout(() => void this.wake(), GATHER_MS);
      this.desk.gathers(true);
    }
  }

  private stopGathering(): void {
    clearTimeout(this.gathering);
    this.gathering = undefined;
    this.desk.gathers(false);
  }

  private async wake(): Promise<void> {
    const told = this.due();
    const runs = told.filter(({ ending }) => ending.run);
    const others = told.filter(({ ending }) => !ending.run);

    this.kept = this.kept.filter((news) => !told.includes(news));
    this.gathering = undefined;

    if (others.length > 0) {
      const name = named(others.map(({ ending }) => ending));

      await this.tell({ name, report: this.text(others) }, others);
    }

    for (const news of runs) {
      await this.tell(news.ending.run, [news]);
    }

    if (!this.gathering) {
      this.desk.gathers(false);
    }
  }

  private due(): Kept[] {
    return this.desk.inTurn() ? this.kept.filter(({ ending }) => ending.run) : this.kept;
  }

  private async tell(ended: Ended | undefined, news: Kept[]): Promise<void> {
    if (!ended) {
      return;
    }

    const { failed, text } = await this.desk.ask.call({ kind: "runEnded", ...ended });

    if (failed) {
      logError("codex: a wake", text);
      this.kept = [...news, ...this.kept];
    }
  }

  private text(news: Kept[]): string {
    return written(news.map(({ ending }) => ending));
  }
}
