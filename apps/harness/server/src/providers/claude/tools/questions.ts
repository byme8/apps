import type { Question, QuestionChoice, ToolContent } from "../../../protocol";
import { type Fields, fieldsOf, text } from "../fields";

export const QUESTION_TOOL = "AskUserQuestion";
export const DECLINED = "The user declined to answer.";

function readAll<T>(value: unknown, read: (item: Fields) => T | undefined): T[] | undefined {
  if (!Array.isArray(value) || value.length === 0) {
    return undefined;
  }

  const items: T[] = [];

  for (const given of value) {
    const item = read(fieldsOf(given));

    if (item === undefined) {
      return undefined;
    }

    items.push(item);
  }

  return items;
}

function choiceIn(given: Fields): QuestionChoice | undefined {
  const label = text(given.label);
  const description = text(given.description);
  const preview = text(given.preview);

  if (!label || description === undefined) {
    return undefined;
  }

  return { label, description, ...(preview ? { preview } : {}) };
}

function questionIn(given: Fields): Question | undefined {
  const header = text(given.header);
  const asked = text(given.question);
  const choices = readAll(given.options, choiceIn);

  if (header === undefined || !asked || !choices) {
    return undefined;
  }

  return { header, text: asked, multiple: given.multiSelect === true, choices };
}

export function questionsIn(input: Fields): Question[] | undefined {
  return readAll(input.questions, questionIn);
}

export function questionTitle(input: Fields): string {
  const headers = questionsIn(input)?.map(({ header }) => header.trim()) ?? [];
  const named = headers.filter((header) => header !== "").join(", ");

  return named ? `Question: ${named}` : "Question";
}

function shown(paragraphs: string[]): ToolContent {
  return { kind: "text", value: paragraphs.join("\n\n") };
}

export function askedContent(tool: string, input: Fields): ToolContent | undefined {
  const questions = tool === QUESTION_TOOL ? questionsIn(input) : undefined;

  if (!questions) {
    return undefined;
  }

  return shown(
    questions.map((question) => {
      const labels = question.choices.map(({ label }) => `- ${label}`);

      return [question.text, ...labels].join("\n");
    }),
  );
}

export function isDeclined(tool: string, said: ToolContent[]): boolean {
  const isRefusal = said.some(({ kind, value }) => kind === "text" && value.includes(DECLINED));

  return tool === QUESTION_TOOL && isRefusal;
}

export function answeredContent(tool: string, result: unknown): ToolContent | undefined {
  const answered = fieldsOf(result);
  const questions = tool === QUESTION_TOOL ? questionsIn(answered) : undefined;

  if (!questions) {
    return undefined;
  }

  const answers = fieldsOf(answered.answers);

  return shown(
    questions.map((question) => `${question.text}\n${text(answers[question.text]) ?? "No answer"}`),
  );
}
