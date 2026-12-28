import type { Ask, Called, HarnessCall, LookUp, Update } from "./protocol";

const ANSWER_LIMIT_MS = 10_000;
const TOO_LATE = "Harness did not answer in time.";

const CALL_TOO_LATE =
  "Harness did not answer in time. It may still have done this, so do not repeat the call.";

export const CLOSED = "The conversation was closed.";

type Send = (update: Update & { thread: number }) => void;
type Outcome<Value> = { value: Value } | { reason: string };

type Open<Value> = {
  thread: number;
  end(outcome: Outcome<Value>): void;
};

class Waiting<Value> {
  private readonly open = new Map<number, Open<Value>>();
  private last = 0;

  constructor(private readonly tooLate: string) {}

  for(thread: number, send: (id: number) => void, tooLate = this.tooLate): Promise<Outcome<Value>> {
    this.last += 1;

    const id = this.last;

    return new Promise((resolve) => {
      const end = (outcome: Outcome<Value>) => {
        clearTimeout(timer);
        this.open.delete(id);
        resolve(outcome);
      };

      const timer = setTimeout(() => end({ reason: tooLate }), ANSWER_LIMIT_MS);

      this.open.set(id, { thread, end });
      send(id);
    });
  }

  answer(thread: number, id: number, value: Value): void {
    const open = this.open.get(id);

    if (open?.thread === thread) {
      open.end({ value });
    }
  }

  drop(thread: number): void {
    for (const open of [...this.open.values()]) {
      if (open.thread === thread) {
        open.end({ reason: CLOSED });
      }
    }
  }
}

const LATE_CALL: Record<HarnessCall["kind"], string> = {
  showPage: CALL_TOO_LATE,
  createThread: CALL_TOO_LATE,
  sendMessage: CALL_TOO_LATE,
  listThreads: TOO_LATE,
  readThread: TOO_LATE,
  listAgents: TOO_LATE,
  stopThread: TOO_LATE,
  settleThread: CALL_TOO_LATE,
  organiseThreads: TOO_LATE,
  createGroup: TOO_LATE,
  editGroup: CALL_TOO_LATE,
};

function unanswered(reason: string): Called {
  return { failed: true, text: reason };
}

export class Lookups {
  private readonly lookUps = new Waiting<string>(TOO_LATE);
  private readonly calls = new Waiting<Called>(CALL_TOO_LATE);

  constructor(private readonly send: Send) {}

  async ask(thread: number, what: LookUp): Promise<string> {
    const outcome = await this.lookUps.for(thread, (lookup) => {
      this.send({ event: "lookUp", data: { lookup, what }, thread });
    });

    if ("reason" in outcome) {
      throw new Error(outcome.reason);
    }

    return outcome.value;
  }

  async call(thread: number, what: HarnessCall): Promise<Called> {
    const send = (call: number) => {
      this.send({ event: "harnessCall", data: { call, what }, thread });
    };

    const outcome = await this.calls.for(thread, send, LATE_CALL[what.kind]);

    return "reason" in outcome ? unanswered(outcome.reason) : outcome.value;
  }

  found(thread: number, lookup: number, text: string): void {
    this.lookUps.answer(thread, lookup, text);
  }

  called(thread: number, call: number, answer: Called): void {
    this.calls.answer(thread, call, answer);
  }

  drop(thread: number): void {
    this.lookUps.drop(thread);
    this.calls.drop(thread);
  }

  asker(thread: number, isCurrent: () => boolean): Ask {
    return {
      lookUp: (what) => {
        return isCurrent() ? this.ask(thread, what) : Promise.reject(new Error(CLOSED));
      },
      call: (what) => {
        return isCurrent() ? this.call(thread, what) : Promise.resolve(unanswered(CLOSED));
      },
    };
  }
}
