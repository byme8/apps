import type { AskedQuestion, Filled, KindForm, PlannedStep } from "../../link/types";

const FIRST_QUESTION: AskedQuestion = {
  header: "Width",
  text: "What should happen to the rows when the window becomes narrower?",
  choices: "Measure them again\nEstimate their height",
  isMultiple: false,
};

export const NEXT_QUESTION: AskedQuestion = {
  header: "Tests",
  text: "Which tests should I write?",
  choices: "Unit tests\nA test of the whole list\nNone",
  isMultiple: false,
};

const FIRST_STEPS: PlannedStep[] = [
  { text: "Read the list", progress: "completed" },
  { text: "Measure the rows again", progress: "inProgress" },
  { text: "Run the tests", progress: "pending" },
];

export const NEXT_STEP: PlannedStep = { text: "Show the result", progress: "pending" };

export function startOf({ kind, fields, asks }: KindForm): Filled {
  return {
    kind,
    texts: fields.map(({ text }) => text),
    asks: asks ?? false,
    finish: "completed",
    questions: kind === "question" ? [FIRST_QUESTION] : [],
    steps: kind === "plan" ? FIRST_STEPS : [],
  };
}

export function goOf({ kind, asks, finish, questions }: Filled): string {
  switch (kind) {
    case "think":
      return "Show thought";
    case "plan":
      return "Show plan";
    case "question":
      return questions.length === 1 ? "Ask question" : "Ask questions";
    case "page":
    case "blockedPage":
    case "pageFile":
      return "Show page";
    case "changeSource":
      return "Change source";
    default:
      break;
  }

  if (asks) {
    return "Ask for permission";
  }

  return finish === "later" ? "Start" : "Run";
}
