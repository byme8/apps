import type { Request } from "../link/types";

export type HeadWords = { name: string; said: string; of: string | null; label: string };

function labelled(name: string, said: string, of: string | null = null): HeadWords {
  const line = said.trimEnd().replaceAll("\n", " ");

  return { name, said: line, of, label: `${name}: ${line}` };
}

export function headOf({ title, ask }: Request, at: number, command: string | null): HeadWords {
  if (ask.kind === "permission") {
    return labelled("Permission", `${ask.question} ${title || (command ?? "")}`);
  }

  const question = ask.questions[at];
  const count = ask.questions.length;
  const of = count > 1 ? `${at + 1}/${count}` : null;

  return labelled(question?.header.trim() || "Question", question?.text ?? "", of);
}
