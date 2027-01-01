import type { Answer, Question } from "../protocol";
import { answerText } from "./checks";

export const DECLINED = "The user declined to answer.";

export function titleOf(questions: Question[]): string {
  const headers = questions.map(({ header }) => header.trim());
  const named = headers.filter((header) => header !== "").join(", ");

  return named ? `Question: ${named}` : "Question";
}

export function askedText(questions: Question[]): string {
  const asked = questions.map(({ text, choices }) => {
    return [text, ...choices.map(({ label }) => `- ${label}`)].join("\n");
  });

  return asked.join("\n\n");
}

export function answeredText(questions: Question[], answers: Answer[]): string {
  const answered = questions.map(({ text }, at) => {
    const answer = answers[at];

    return `${text}\n${answer ? answerText(answer) : "No answer"}`;
  });

  return answered.join("\n\n");
}
