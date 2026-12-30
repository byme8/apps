import { log, logError } from "../../../log";
import { chooseSmallWay } from "../environment";
import { emitLongHistory } from "../keeping/long";
import { emitMixedHistory } from "../keeping/mixed";
import { inName } from "../persona";
import type { Act } from "../script/act";
import type {
  AnswerSenderStep,
  AskStep,
  CallStep,
  Ending,
  LookUpStep,
  QuestionStep,
  Step,
} from "../script/step";
import { say } from "../script/steps";
import { Acting } from "./acting";
import type { Pace } from "./pace";
import type { Stage } from "./stage";
import type { Steering } from "./steering";
import { stream } from "./stream";
import { Tools } from "./tools";

const EXIT_CODE = 1;

type StepOf<Do extends Step["do"]> = Extract<Step, { do: Do }>;
type ShownStep = StepOf<"say" | "think" | "wait" | "background" | "subAgents" | "use" | "plan">;

type QuietStep = StepOf<
  | "later"
  | "leavePlanMode"
  | "command"
  | "history"
  | "mixedHistory"
  | "compact"
  | "forget"
  | "elsewhere"
  | "limits"
  | "small"
  | "write"
  | "exit"
>;

export class Player {
  readonly later: Step[] = [];
  private readonly tools: Tools;

  constructor(
    private readonly stage: Stage,
    private readonly pace: Pace,
    private readonly steering: Steering,
  ) {
    this.tools = new Tools(stage, pace);
  }

  async perform(steps: Step[]): Promise<Ending | undefined> {
    await this.pace.pause(0);

    const ending = await this.play(steps);

    await this.pace.step();

    return ending;
  }

  async performLater(steps: Step[]): Promise<void> {
    try {
      await this.perform(steps);
      this.stage.keeping.replied();
    } catch (error) {
      if (!this.pace.owner.aborted && !this.pace.isStopped) {
        logError("work after a turn", error);
      }
    }
  }

  private async play(steps: Step[]): Promise<Ending | undefined> {
    for (const step of steps) {
      this.steering.readAll();

      const ending = await this.run(step);

      if (ending) {
        return ending;
      }
    }

    return undefined;
  }

  private async run(step: Step): Promise<Ending | undefined> {
    switch (step.do) {
      case "ask":
        return this.ask(step);
      case "question":
        return this.question(step);
      case "lookUp":
        return this.lookUp(step);
      case "call":
        return this.call(step);
      case "answerSender":
        return this.answerSender(step);
      case "together":
        return this.together(step.steps);
      case "inSubAgent":
        return new Player(this.stage.inside(step.id), this.pace, this.steering).play(step.steps);
      case "acts":
        return this.replay(step.acts);
      case "end":
        return this.ending(step.ending);
      default:
        await this.show(step);

        return undefined;
    }
  }

  private async show(step: ShownStep | QuietStep): Promise<void> {
    switch (step.do) {
      case "say":
        return stream(this.stage, this.pace, { event: "text", text: step.text });
      case "think":
        return stream(this.stage, this.pace, { event: "thought", text: step.text });
      case "wait":
        return this.pace.pause(step.ms);
      case "background":
        await this.pace.step();

        return this.stage.setBackground(step.working);
      case "subAgents":
        await this.pace.step();

        return step.change(this.stage.subAgents);
      case "use":
        return this.tools.use(await this.stage.cardOf(step.card));
      case "plan":
        await this.pace.step();

        return this.stage.sink({ event: "plan", data: step.steps });
      default:
        return this.change(step);
    }
  }

  private async change(step: QuietStep): Promise<void> {
    switch (step.do) {
      case "later":
        this.later.push(...step.steps);

        return;
      case "leavePlanMode":
        return this.leavePlanMode();
      case "command":
        this.stage.commands.add(step.command);

        return this.stage.sink({ event: "commands", data: this.stage.commands.list() });
      case "history":
        return emitLongHistory(this.stage, step.messages);
      case "mixedHistory":
        return emitMixedHistory(this.stage);
      case "compact":
        await this.pace.step();

        return this.stage.compact(step.before, step.summary);
      case "forget":
        return this.stage.keeping.discard();
      case "elsewhere":
        return this.stage.keeping.continueElsewhere();
      case "limits":
        return this.stage.tellLimits(step.used);
      case "small":
        return chooseSmallWay(step.way);
      case "write":
        return this.stage.write(step.path, step.content);
      case "exit":
        await this.pace.step();
        log(inName(step.said, this.stage.persona));
        process.exit(EXIT_CODE);
    }
  }

  private ending(ending: Ending): Ending {
    if (ending.event !== "failed") {
      return ending;
    }

    const message = inName(ending.data.message, this.stage.persona);

    return { ...ending, data: { ...ending.data, message } };
  }

  private async ask(step: AskStep): Promise<Ending | undefined> {
    const isAllowed = await this.tools.ask(step);

    return this.play(isAllowed ? step.yes : step.no);
  }

  private async question(step: QuestionStep): Promise<Ending | undefined> {
    const answers = await this.tools.question(step);

    return this.play(answers ? step.answered(answers) : step.declined);
  }

  private async lookUp(step: LookUpStep): Promise<Ending | undefined> {
    const answer = await this.tools.lookUp(step.what);

    return answer === undefined ? undefined : this.play(step.found(answer));
  }

  private async call(step: CallStep): Promise<Ending | undefined> {
    return this.play(step.called(await this.tools.call(step.what)));
  }

  private async answerSender({ text }: AnswerSenderStep): Promise<Ending | undefined> {
    const thread = this.stage.sender;

    if (thread === undefined) {
      return this.play([say("Nobody wrote to me.")]);
    }

    await this.tools.call({ kind: "sendMessage", thread, text });

    return undefined;
  }

  private async together(steps: Step[]): Promise<Ending | undefined> {
    const endings = await Promise.all(steps.map((step) => this.run(step)));

    return endings.find((ending) => ending !== undefined);
  }

  private async replay(acts: Act[]): Promise<Ending | undefined> {
    const acting = new Acting(this.stage);

    for (const [at, act] of acts.entries()) {
      const { ending } = await acting.run(act, this.pace);

      if (ending) {
        this.later.push({ do: "acts", acts: acts.slice(at + 1) });

        return ending;
      }
    }

    await acting.settled(this.pace.owner);

    return undefined;
  }

  private leavePlanMode(): void {
    if (this.stage.options.mode === "plan") {
      this.stage.options.setMode("default");
      this.stage.sendOptions();
    }
  }
}
