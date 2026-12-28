import type { Asks, RunFoot, Request, SubAgent } from "../link/types";
import { asksQuestions } from "../requests/shown";

export type FootWords = { said: string; asks: Asks | null };

const TAKES_NONE = "A sub-agent takes no messages. Write to the thread instead.";
const THREAD_WAITS = "The thread is waiting for you.";

const OWN: Record<Asks, string> = {
  permission: "Waiting for your permission. Answer it in the thread.",
  question: "It has a question for you. Answer it in the thread.",
};

type Around = { agent: string; run: SubAgent | undefined; requests: readonly Request[] };

export function footOf(foot: RunFoot | null, { agent, run, requests }: Around): FootWords {
  if (foot?.asks) {
    return { said: OWN[foot.asks], asks: foot.asks };
  }

  if (foot && foot.request !== null) {
    const request = requests.find(({ id }) => id === foot.request);

    return { said: THREAD_WAITS, asks: asksQuestions(request) ? "question" : "permission" };
  }

  const isSilent = foot !== null && !foot.hasReported && run !== undefined;

  if (isSilent && run.state !== "working") {
    return { said: `${agent} did not report what this one did.`, asks: null };
  }

  return { said: TAKES_NONE, asks: null };
}
