import type { PermissionResult } from "@anthropic-ai/claude-agent-sdk";

import type { Answer, Question } from "../../../protocol";
import { wellFormed } from "../../../text";
import { answerText, requireAnswers } from "../../checks";
import type { Fields, ToolUse } from "../fields";
import { DECLINED, questionsIn } from "../tools/questions";
import { type Desk, OpenRequests, refusedAsTooLarge, tooLarge } from "./open";

type Asked = { input: Fields; questions: Question[] };

const NOT_UNDERSTOOD =
  "The user was not asked: every question needs its text, a header and options with a label " +
  "and a description.";

function resultOf({ input, questions }: Asked, answers: Answer[] | null): PermissionResult {
  if (answers === null) {
    return { behavior: "deny", message: DECLINED };
  }

  requireAnswers(questions, answers);

  const texts = answers.map((answer, at) => [questions[at]?.text, answerText(answer)]);

  return {
    behavior: "allow",
    updatedInput: { questions: input.questions, answers: Object.fromEntries(texts) },
  };
}

export class Questions {
  private readonly requests: OpenRequests<Asked>;

  constructor(private readonly desk: Desk) {
    this.requests = new OpenRequests("questionClosed", desk);
  }

  async ask(use: ToolUse, signal: AbortSignal): Promise<PermissionResult> {
    const input = wellFormed(use.input);
    const questions = questionsIn(input);

    if (!questions) {
      return { behavior: "deny", message: NOT_UNDERSTOOD };
    }

    const tool = this.desk.calls.describe({ ...use, input });

    if (refusedAsTooLarge(this.desk, tool, questions)) {
      return tooLarge();
    }

    const kept = { input, questions };
    const { request, answered } = this.requests.open(use.id, signal, kept);

    this.desk.sink({ event: "question", data: { request, tool, questions } });

    return answered;
  }

  reply(request: number, answers: Answer[] | null): void {
    this.requests.settle(request, (asked) => resultOf(asked, answers));
  }

  stop(): void {
    this.requests.stop();
  }
}
