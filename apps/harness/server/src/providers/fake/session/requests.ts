import type { Answer, Choice, Question } from "../../../protocol";
import { requireAnswers, requireChoice } from "../../checks";

type Pending<Kept, Given> = { kept: Kept; settle: (given: Given | undefined) => void };
type Asked<Given> = { request: number; given: Promise<Given | undefined> };

export class OpenRequests<Kept, Given> {
  private readonly pending = new Map<number, Pending<Kept, Given>>();

  constructor(private readonly nextRequest: () => number) {}

  open(kept: Kept, signal: AbortSignal): Asked<Given> {
    const request = this.nextRequest();

    const given = new Promise<Given | undefined>((resolve, reject) => {
      const stop = () => {
        this.pending.delete(request);
        reject(signal.reason);
      };

      const settle = (answer: Given | undefined) => {
        signal.removeEventListener("abort", stop);
        resolve(answer);
      };

      signal.addEventListener("abort", stop, { once: true });
      this.pending.set(request, { kept, settle });
    });

    return { request, given };
  }

  keptFor(request: number): Kept | undefined {
    return this.pending.get(request)?.kept;
  }

  settle(request: number, given: Given | undefined): boolean {
    const open = this.pending.get(request);

    this.pending.delete(request);
    open?.settle(given);

    return open !== undefined;
  }
}

export class Requests {
  readonly permissions: OpenRequests<Choice[], string>;
  readonly questions: OpenRequests<Question[], Answer[] | null>;
  private lastRequest = 0;

  constructor() {
    const nextRequest = () => ++this.lastRequest;

    this.permissions = new OpenRequests(nextRequest);
    this.questions = new OpenRequests(nextRequest);
  }

  answer(request: number, choice: string): void {
    const offered = this.permissions.keptFor(request);

    if (offered) {
      requireChoice(offered, choice);
    }

    this.permissions.settle(request, choice);
  }

  reply(request: number, answers: Answer[] | null): void {
    const questions = this.questions.keptFor(request);

    if (questions && answers) {
      requireAnswers(questions, answers);
    }

    this.questions.settle(request, answers);
  }
}
