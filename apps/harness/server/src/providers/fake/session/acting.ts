import { existsSync } from "node:fs";

import { log } from "../../../log";
import type { Question } from "../../../protocol";
import { inName } from "../persona";
import type { Act } from "../script/act";
import type { Card, Ending } from "../script/step";
import type { Pace } from "./pace";
import type { Stage } from "./stage";
import { stream } from "./stream";
import { type Detached, Tools } from "./tools";

const RUN_MS = 700;
const NOT_SHOWN = "Show a page from this file first.";
const EXIT_CODE = 1;
const EXIT_SAID = "The fake agent has ended the server, as it was asked to.";

type UseAct = Extract<Act, { do: "tool" | "ask" }>;
type Closing = { owner: AbortSignal; closed: Promise<unknown> };

type PageAct = Extract<Act, { do: "page" }>;
type ChangeAct = Extract<Act, { do: "changeFile" }>;
type PlainAct = Exclude<Act, UseAct | PageAct | ChangeAct | { do: "say" | "think" | "question" }>;

export type Done = { id?: string; ending?: Ending; refused?: string };

export class Acting {
  private readonly ids = new Map<string, string>();
  private readonly closing = new Map<string, Closing>();

  constructor(private readonly stage: Stage) {}

  async run(act: Act, pace: Pace): Promise<Done> {
    switch (act.do) {
      case "say":
        await stream(this.stage, pace, { event: "text", text: act.text });

        return {};
      case "think":
        await stream(this.stage, pace, { event: "thought", text: act.text });

        return {};
      case "tool":
      case "ask":
        return this.named(act.id, await this.use(act, pace));
      case "question":
        return this.named(act.id, await this.question(act.questions, pace));
      case "page":
        return this.page(act, pace);
      case "changeFile":
        return this.changeFile(act, pace);
      default:
        return this.runOther(act, pace);
    }
  }

  async settled(owner: AbortSignal): Promise<void> {
    const own = [...this.closing].filter(([, closing]) => closing.owner === owner);

    await Promise.all(own.map(([, { closed }]) => closed));

    for (const [id] of own) {
      this.closing.delete(id);
    }
  }

  private async page({ title, html, file }: PageAct, pace: Pace): Promise<Done> {
    const path = file === undefined ? undefined : this.stage.pages.pathOf(file);

    if (path !== undefined) {
      await this.stage.write(path, html);
    }

    const source = path === undefined ? { html } : { path };
    const what = { kind: "showPage", title, ...source } as const;
    const { failed, text } = await new Tools(this.stage, pace).call(what);

    return failed ? { refused: text } : {};
  }

  private async changeFile({ file, html }: ChangeAct, pace: Pace): Promise<Done> {
    const path = this.stage.pages.pathOf(file);

    await pace.step();

    if (!existsSync(path)) {
      return { refused: NOT_SHOWN };
    }

    await this.stage.write(path, html);

    return {};
  }

  private async runOther(act: PlainAct, pace: Pace): Promise<Done> {
    switch (act.do) {
      case "toolDone":
        await new Tools(this.stage, pace).complete(this.idOf(act.id), act.outcome, act.output);

        return {};
      case "await":
        await this.untilClosed(this.idOf(act.id));

        return {};
      case "withdraw":
        await pace.step();
        this.stage.work.withdraw(this.idOf(act.id));
        await this.untilClosed(this.idOf(act.id));

        return {};
      case "plan":
        await pace.step();
        this.stage.sink({ event: "plan", data: act.steps });

        return {};
      default:
        await pace.step();

        return { ending: await this.end(act, pace) };
    }
  }

  private async end(
    act: Extract<Act, { do: "end" | "fail" | "exit" }>,
    pace: Pace,
  ): Promise<Ending> {
    switch (act.do) {
      case "end":
        this.stage.work.withdrawAll(pace.owner);
        await this.settled(pace.owner);

        return { event: "turnEnded", data: { reason: act.reason } };
      case "fail":
        return { event: "failed", data: act.failure };
      case "exit":
        log(inName(EXIT_SAID, this.stage.persona));
        process.exit(EXIT_CODE);
    }
  }

  private async use({ do: what, tool, finish }: UseAct, pace: Pace): Promise<string> {
    const card: Card = { ...tool, outcome: "completed", ms: RUN_MS };
    const tools = new Tools(this.stage, pace);

    if (what === "tool") {
      return tools.useByHand(card, finish);
    }

    return this.detached(await tools.askByHand(card, finish), pace);
  }

  private async question(questions: Question[], pace: Pace): Promise<string> {
    return this.detached(await new Tools(this.stage, pace).questionByHand(questions), pace);
  }

  private detached({ id, closed }: Detached, { owner }: Pace): string {
    this.closing.set(id, { owner, closed: closed.catch(() => undefined) });

    return id;
  }

  private async untilClosed(id: string): Promise<void> {
    await this.closing.get(id)?.closed;
  }

  private named(recorded: string | undefined, id: string): Done {
    if (recorded !== undefined) {
      this.ids.set(recorded, id);
    }

    return { id };
  }

  private idOf(recorded: string): string {
    return this.ids.get(recorded) ?? recorded;
  }
}
