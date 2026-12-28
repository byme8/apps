import type { Answer, Question, QuestionChoice, ToolContent } from "../../../protocol";
import type { Card } from "./step";

type Offered = Omit<Question, "multiple">;

export function choice(label: string, description: string, preview?: string): QuestionChoice {
  return { label, description, ...(preview === undefined ? {} : { preview }) };
}

export function pickOne(question: Offered): Question {
  return { ...question, multiple: false };
}

export function pickSeveral(question: Offered): Question {
  return { ...question, multiple: true };
}

function paragraphs(texts: string[]): ToolContent {
  return { kind: "text", value: texts.join("\n\n") };
}

export function questionCard(questions: Question[]): Card {
  const asked = questions.map(({ text, choices }) => {
    return [text, ...choices.map(({ label }) => `- ${label}`)].join("\n");
  });

  return {
    title: `Question: ${questions.map(({ header }) => header).join(", ")}`,
    kind: "question",
    before: [paragraphs(asked)],
    after: [],
    outcome: "completed",
    ms: 0,
  };
}

export function firstChoices(questions: Question[]): Answer[] {
  return questions.map(({ choices }) => {
    return { labels: choices.slice(0, 1).map(({ label }) => label) };
  });
}

export function answeredContent(questions: Question[], answers: string[]): ToolContent {
  return paragraphs(questions.map(({ text }, at) => `${text}\n${answers[at] ?? "No answer"}`));
}
