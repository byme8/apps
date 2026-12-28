import type { Question, Request } from "../link/types";

export type Place = {
  shown: number;
  index: number;
  isFolded: boolean;
  steps: Readonly<Record<number, number>>;
};

export function stepOf(place: Place, { id, ask }: Request): number {
  const at = place.steps[id] ?? 0;

  return ask.kind === "questions" && at < ask.questions.length ? at : 0;
}

export function asksQuestions(request: Request | undefined): boolean {
  return request?.ask.kind === "questions";
}

export function next(
  requests: readonly Request[],
  place: Place | undefined,
  isTyping: boolean,
): Place | undefined {
  const index = requests.findIndex(({ id }) => id === place?.shown);

  if (place && index >= 0) {
    return index === place.index ? place : { ...place, index };
  }

  const at = Math.min(place?.index ?? 0, requests.length - 1);
  const request = requests[at];

  return request && showing(place, { request, index: at }, isTyping && asksQuestions(request));
}

export function showing(
  place: Place | undefined,
  { request, index }: { request: Request; index: number },
  isFolded: boolean,
): Place {
  return { shown: request.id, index, isFolded, steps: place?.steps ?? {} };
}

export function walked(requests: readonly Request[], place: Place, by: -1 | 1): Place {
  const index = place.index + by;
  const request = requests[index];

  return request ? showing(place, { request, index }, place.isFolded) : place;
}

export function firstToAnswer(requests: readonly Request[]): number {
  return Math.max(
    requests.findIndex((request) => !asksQuestions(request)),
    0,
  );
}

function hasAnswer({ isMultiple, isOther, typed, picked }: Question, own: string): boolean {
  const isWritten = own.trim() !== "";
  const isHeard = own === typed;
  const isOwn = isHeard ? isOther : isWritten || (isOther && !isMultiple);

  return isOwn ? isWritten : picked.length > 0;
}

export function canGoOn(questions: readonly Question[], at: number, own: string): boolean {
  const isLast = at + 1 === questions.length;

  return questions.every((question, one) => {
    const isAsked = one === at || isLast;

    return !isAsked || hasAnswer(question, one === at ? own : question.typed);
  });
}
