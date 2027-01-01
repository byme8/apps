import type { Question } from "../../../protocol";
import type { ItemTold } from "../link/types";
import { asideAsked } from "./types";

export type Aside = { id: string; questions: Question[] };

const TOOL = "request_user_input_async";
const TAG = "send_user_message_question_reply";
const QUESTION_BYTES = 512;

export function isAsking(item: ItemTold): boolean {
  return item.type === "agentMessage" && asideAsked.safeParse(item).success;
}

export function asideOf(item: ItemTold): Aside {
  const { id, questions } = asideAsked.parse(item);

  return {
    id,
    questions: questions.map(({ title, options }) => ({
      header: "",
      text: title,
      multiple: false,
      choices: (options ?? []).map((label) => ({ label, description: "" })),
    })),
  };
}

function shortTitle(text: string): string {
  let short = "";
  let size = 0;

  for (const char of text.replaceAll(/\s*\n\s*/g, " ")) {
    size += Buffer.byteLength(char);

    if (size > QUESTION_BYTES) {
      break;
    }

    short += char;
  }

  return short;
}

export function asideReply({ id, questions }: Aside, answers: string[]): string {
  const replies = questions.map(({ text }, at) => ({
    answer: answers[at] ?? "",
    question: shortTitle(text),
    questionItemId: JSON.stringify([TOOL, id, at]),
  }));

  return `<${TAG}>\n${JSON.stringify(replies)}\n</${TAG}>`;
}
