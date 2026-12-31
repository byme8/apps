import type {
  Answer,
  Called,
  HarnessCall,
  LookUp,
  Question,
  ToolContent,
  ToolPatch,
  ToolStatus,
} from "../../../protocol";
import { answerText } from "../../checks";
import { finished } from "../../threads";
import type { Finish, Outcome } from "../script/act";
import { NO_CARD, callCard, lookUpCard } from "../script/cards";
import { answeredContent, firstChoices, questionCard } from "../script/questions";
import type { AskStep, Card, QuestionStep } from "../script/step";
import { DECLINED, REJECTED, WITHDRAWN, diffsOf, said } from "../script/text";
import { carriedOut } from "../symbols";
import { aboutRun, playCall } from "../worker";
import { Asking } from "./asking";
import type { Pace } from "./pace";
import type { Stage } from "./stage";

export type Detached = { id: string; closed: Promise<unknown> };

export class Tools {
  private readonly asking: Asking;

  constructor(
    private readonly stage: Stage,
    private readonly pace: Pace,
  ) {
    this.asking = new Asking(stage, pace);
  }

  async use(card: Card): Promise<void> {
    await this.finish(await this.begin(card), card);
  }

  async ask({ card, withdrawnAfter }: AskStep): Promise<boolean> {
    const tool = await this.begin(card);
    const choice = this.knownChoice(card) ?? (await this.choice(tool, card, withdrawnAfter));
    const isAllowed = this.isAllowed(tool, card, choice);

    if (isAllowed) {
      await this.finish(tool, card);
    }

    return isAllowed;
  }

  async question({ questions, withdrawnAfter }: QuestionStep): Promise<string[] | undefined> {
    const tool = await this.begin(questionCard(questions));

    if (this.pace.answer !== undefined) {
      return this.answered(tool, questions, this.pace.answer ? firstChoices(questions) : null);
    }

    const opened = await this.asking.questions(tool, questions);

    return this.answered(tool, questions, await this.asking.given(opened, withdrawnAfter));
  }

  async lookUp(what: LookUp): Promise<string | undefined> {
    const { id } = await this.begin(lookUpCard(what));

    try {
      const answer = await this.stage.ask.lookUp(what);

      await this.pace.step();
      this.end(id, "completed", [said(answer)]);

      return answer;
    } catch (error) {
      await this.pace.step();
      this.end(id, "failed", [said(error instanceof Error ? error.message : String(error))]);

      return undefined;
    }
  }

  async call(what: HarnessCall): Promise<Called> {
    if (NO_CARD.has(what.kind)) {
      await this.pace.step();

      return this.stage.ask.call(what);
    }

    const { id } = await this.begin(callCard(what));
    const answer = await this.stage.ask.call(what);

    await this.pace.step();
    this.stage.sink({ event: "tool", data: { id, ...finished(what.kind, answer) } });
    this.stage.work.finished(id);

    return answer;
  }

  async useByHand(card: Card, finish: Finish): Promise<string> {
    const tool = await this.begin(card);

    await this.settle(tool, card, finish);

    return tool.id;
  }

  async askByHand(card: Card, finish: Finish): Promise<Detached> {
    const tool = await this.begin(card);
    const opened = await this.asking.permission(tool, card);

    const closed = opened.given.then(async (choice) => {
      if (this.isAllowed(tool, card, choice)) {
        await this.settle(tool, card, finish);
      }
    });

    return { id: tool.id, closed };
  }

  async questionByHand(questions: Question[]): Promise<Detached> {
    const tool = await this.begin(questionCard(questions));
    const { given } = await this.asking.questions(tool, questions);

    return {
      id: tool.id,
      closed: given.then((answers) => this.answered(tool, questions, answers)),
    };
  }

  async complete(id: string, outcome: Outcome, output: string): Promise<void> {
    await this.pace.step();

    const card = this.stage.work.cardOf(id);

    if (card) {
      const shown = output.trim() === "" ? [] : [said(output)];

      this.end(id, outcome, [...diffsOf(card.before), ...shown]);
    }
  }

  private async begin(card: Card): Promise<ToolPatch> {
    await this.pace.step();

    const tool: ToolPatch = {
      id: this.stage.nextId(),
      title: card.title,
      kind: card.kind,
      status: "pending",
      paths: this.stage.pathsOf(card),
      ...(card.before.length > 0 ? { content: this.stage.shown(card.before) } : {}),
      ...(card.input ? { input: card.input } : {}),
      ...(card.run ? { run: aboutRun(card.run) } : {}),
    };

    this.stage.sink({ event: "tool", data: tool });
    this.stage.work.started({ id: tool.id, card, life: this.pace });

    return tool;
  }

  private async settle(tool: ToolPatch, card: Card, finish: Finish): Promise<void> {
    if (finish !== "later") {
      return this.finish(tool, { ...card, outcome: finish });
    }

    this.stage.sink({ event: "tool", data: { id: tool.id, status: "inProgress" } });
    this.stage.work.leave(tool.id);
  }

  private async finish({ id }: ToolPatch, card: Card): Promise<void> {
    if (card.run) {
      const left = await playCall({ id, run: card.run, stage: this.stage, pace: this.pace });

      if (left !== undefined) {
        return this.end(id, "completed", [said(left)]);
      }
    }

    await this.pace.pause(card.ms);
    await this.pace.step();

    if (card.images) {
      this.stage.sink({ event: "tool", data: { id, images: card.images } });
    }

    const { outcome, after } = await carriedOut(card, this.stage.ask);

    this.end(id, outcome, after);
  }

  private end(id: string, status: ToolStatus, content: ToolContent[]): void {
    this.stage.sink({ event: "tool", data: { id, status, content: this.stage.shown(content) } });
    this.stage.work.finished(id);
  }

  private knownChoice(card: Card): string | undefined {
    if (this.stage.allowed.covers(card)) {
      return "allow";
    }

    if (this.pace.answer === undefined) {
      return undefined;
    }

    return this.pace.answer ? "allow" : "deny";
  }

  private async choice(
    tool: ToolPatch,
    card: Card,
    after: number | undefined,
  ): Promise<string | undefined> {
    return this.asking.given(await this.asking.permission(tool, card), after);
  }

  private isAllowed({ id }: ToolPatch, card: Card, choice: string | undefined): boolean {
    if (choice === "always") {
      this.stage.allowed.add(card);
      this.stage.sendOptions();
    }

    if (choice === "allow" || choice === "always") {
      return true;
    }

    const status = choice === undefined ? "withdrawn" : "rejected";
    const reason = choice === undefined ? WITHDRAWN : REJECTED;

    this.end(id, status, [...diffsOf(card.before), said(reason)]);

    return false;
  }

  private answered(
    { id }: ToolPatch,
    questions: Question[],
    answers: Answer[] | null | undefined,
  ): string[] | undefined {
    if (answers) {
      const texts = answers.map(answerText);

      this.end(id, "completed", [answeredContent(questions, texts)]);

      return texts;
    }

    const { before } = questionCard(questions);
    const status = answers === null ? "declined" : "withdrawn";
    const reason = answers === null ? DECLINED : WITHDRAWN;

    this.end(id, status, [...before, said(reason)]);

    return undefined;
  }
}
