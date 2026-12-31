import type { CanUseTool } from "@anthropic-ai/claude-agent-sdk";

import type { Answer } from "../../../protocol";
import type { Sink } from "../../provider";
import type { ToolCalls } from "../tools/calls";
import { isHarnessTool } from "../tools/harness";
import { symbolKind } from "../tools/symbols";
import { QUESTION_TOOL } from "../tools/questions";
import { STOPPED } from "../tools/result";
import { WITHDRAWN } from "./open";
import { Permissions } from "./permissions";
import { Questions } from "./questions";

export class Asking {
  private readonly permissions: Permissions;
  private readonly questions: Questions;
  private lastRequest = 0;

  constructor(
    private readonly calls: ToolCalls,
    private readonly stopping: () => boolean,
    sink: Sink,
  ) {
    const desk = { calls, nextRequest: () => ++this.lastRequest, sink };

    this.permissions = new Permissions(desk);
    this.questions = new Questions(desk);
  }

  readonly ask: CanUseTool = async (tool, input, asked) => {
    if (this.stopping()) {
      return { behavior: "deny", message: STOPPED, interrupt: true };
    }

    if (asked.signal.aborted) {
      this.calls.withdraw(asked.toolUseID);

      return { behavior: "deny", message: WITHDRAWN };
    }

    if (isHarnessTool(tool) || symbolKind(tool)) {
      return { behavior: "allow" };
    }

    const use = { id: asked.toolUseID, tool, input };

    if (tool === QUESTION_TOOL) {
      return this.questions.ask(use, asked.signal);
    }

    return this.permissions.ask(use, asked);
  };

  answer(request: number, choice: string): void {
    this.permissions.answer(request, choice);
  }

  reply(request: number, answers: Answer[] | null): void {
    this.questions.reply(request, answers);
  }

  stop(): void {
    this.permissions.stop();
    this.questions.stop();
  }
}
