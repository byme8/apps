import {
  type Answer,
  type Choice,
  type OptionValue,
  type Question,
  RequestError,
  type SessionOption,
} from "../protocol";

function offers(option: SessionOption, value: OptionValue): boolean {
  if (typeof value !== typeof option.value) {
    return false;
  }

  if (typeof value !== "string") {
    return true;
  }

  return option.groups.some(({ values }) => values.some((named) => named.value === value));
}

export function requireOption(options: SessionOption[], id: string, value: OptionValue): void {
  const option = options.find((shown) => shown.id === id);

  if (!option || !offers(option, value)) {
    throw new RequestError("badRequest", "The option or its value is not offered.");
  }
}

export function requireChoice(choices: Choice[], choice: string): void {
  if (!choices.some(({ id }) => id === choice)) {
    throw new RequestError("badRequest", "The choice was not offered.");
  }
}

function timesIn(labels: string[], label: string): number {
  return labels.filter((known) => known === label).length;
}

function requireFitting(question: Question, { labels, other }: Answer): void {
  const offered = question.choices.map(({ label }) => label);
  const isOffered = labels.every((label) => timesIn(labels, label) <= timesIn(offered, label));

  if (!isOffered || other?.trim() === "") {
    throw new RequestError("badRequest", "An answer was not offered, is repeated or is empty.");
  }

  const count = labels.length + (other === undefined ? 0 : 1);
  const isEnough = question.multiple ? count > 0 : count === 1;

  if (!isEnough) {
    throw new RequestError("badRequest", "A question has no answer or too many.");
  }
}

export function requireAnswers(questions: Question[], answers: Answer[]): void {
  if (answers.length !== questions.length) {
    throw new RequestError("badRequest", "The number of answers and of questions differs.");
  }

  for (const [at, question] of questions.entries()) {
    requireFitting(question, answers[at] ?? { labels: [] });
  }
}

export function answerText({ labels, other }: Answer): string {
  return [...labels, ...(other === undefined ? [] : [other])].join(", ");
}
