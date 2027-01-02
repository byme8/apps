import { type Answer, type OptionValue, RequestError, type SessionOption } from "../../../protocol";
import { Stderr, within } from "../../process";
import type { Known, Message, Session, Sink } from "../../provider";
import { Background } from "../background/background";
import { Children } from "../children/children";
import { Commands } from "../commands";
import { Link } from "../link/link";
import { readModels } from "../options/models";
import { Options } from "../options/options";
import { readRequirements } from "../options/requirements";
import { askSmall } from "../small";
import type { Start } from "../start";
import { CodexSymbols } from "../symbols/symbols";
import { Title } from "../title";
import { greet, openThread } from "./beginning";
import { realFolder } from "./given";
import { HarnessServers } from "./harness";
import { Main } from "./main";
import { changeReviewer } from "./reviewer";
import { Turns } from "./turns";

const INTERRUPT_WAIT_MS = 300;

export class CodexSession implements Session {
  read: string[] = [];
  mark: string | undefined;
  private readonly folder: string;
  private readonly sink: Sink;
  private readonly link: Link;
  private readonly complaints = new Stderr();
  private readonly main: Main;
  private readonly children: Children;
  private readonly background: Background;
  private readonly turns: Turns;
  private readonly servers: HarnessServers;
  private readonly commands: Commands;
  private readonly title: Title;
  private choices: Options | undefined;
  private thread = "";
  private over = false;

  constructor({ cli, folder: given, sink, ask, limits, symbols, runs }: Start) {
    const folder = realFolder(given);

    this.folder = folder;
    this.sink = sink;

    this.servers = this.newServers({ ask, symbols, runs });

    this.commands = new Commands({ link: () => this.link, sink, folder });
    this.title = new Title({ sink, answer: (question) => askSmall(cli, question) });
    this.background = new Background({ sink, ask, link: () => this.link, turns: () => this.turns });

    this.main = new Main({
      folder,
      sink,
      link: () => this.link,
      turns: () => this.turns,
      children: () => this.children,
      background: this.background,
      thread: () => this.thread,
      skillsChanged: () => this.thread && this.commands.refresh(),
      limits,
      title: this.title,
      isOver: () => this.over,
      turnCompleted: (params) => this.turnCompleted(params),
    });

    this.turns = this.newTurns();
    this.children = this.newChildren();

    this.link = new Link({
      cli,
      folder,
      sink,
      complained: this.complaints.add,
      noticed: this.children.noticed,
      asked: this.children.asked,
      ended: (reason) => this.lost(reason),
    });
  }

  get id(): string {
    return this.thread;
  }

  stderr(): string {
    return this.complaints.text();
  }

  async open(known?: Known, isFork = false): Promise<void> {
    await greet(this.link);

    const models = await readModels(this.link);
    const requirements = await readRequirements(this.link);
    const { link, folder: cwd, servers } = this;
    const { opened, found } = await openThread({ link, cwd, servers, known, isFork });

    this.main.rows.own = servers.own;
    this.mark = found?.mark;
    this.read = found?.read ?? [];
    this.choices = new Options(models, opened, requirements);
    this.thread = opened.thread.id;
    this.commands.refresh();

    if (!found && !isFork) {
      this.title.begins();
    }
  }

  options(): SessionOption[] {
    return this.choices?.list(this.turns.running?.mode) ?? [];
  }

  prompt(message: Message): void {
    this.requireLiving();

    this.children.goOn();
    this.turns.prompt(this.background.carriedBy(message));
    this.title.asked(message);
  }

  steer(message: Message): Promise<void> {
    this.requireLiving();

    return this.turns.steer(message);
  }

  answer(request: number, choice: string): void {
    this.children.answer(request, choice);
  }

  reply(request: number, answers: Answer[] | null): void {
    this.children.reply(request, answers);
  }

  async setOption(option: string, value: OptionValue): Promise<SessionOption[]> {
    this.requireLiving();

    const { choices, link, thread } = this;
    const turn = this.turns.running;

    choices?.set(option, value, turn?.mode);

    if (choices && turn) {
      await changeReviewer({ link, thread, turn, wanted: () => choices.mode });
    }

    return this.options();
  }

  async interrupt(): Promise<void> {
    this.background.news.hold();
    await Promise.all([this.turns.interrupt(), this.children.stop()]);
    this.background.stopped();
  }

  stopTask(task: string): Promise<void> {
    return this.servers.stopRun(task) ? Promise.resolve() : this.background.commands.stop(task);
  }

  async close(): Promise<void> {
    this.over = true;

    await within(INTERRUPT_WAIT_MS, this.interrupt());

    this.background.end();
    this.servers.end();
    await Promise.all([this.title.stop(), this.link.close()]);
  }

  private newServers({ ask, symbols, runs }: Pick<Start, "ask" | "symbols" | "runs">) {
    const { folder: session, sink } = this;
    const callerOf = (agent: string | undefined) => this.children.callerOf(agent);
    const desk = { ask, session, sink, callerOf, background: () => this.background, runs };

    return new HarnessServers(ask, () => this.thread, symbols ? new CodexSymbols(desk) : undefined);
  }

  private newTurns(): Turns {
    return new Turns({
      sink: this.sink,
      rows: this.main.rows,
      link: () => this.link,
      thread: () => this.thread,
      choices: () => this.choices,
      beside: () => this.servers.forTurn(),
      inputOf: (message) => this.commands.inputOf(message),
      requests: () => this.main.requests,
      isOver: () => this.over,
      detail: () => this.stderr(),
      marked: (mark) => this.marked(mark),
      background: this.background,
      closedAll: () => this.children.showAgain(),
    });
  }

  private newChildren(): Children {
    return new Children({
      folder: this.folder,
      sink: this.sink,
      link: () => this.link,
      own: () => this.servers.own,
      mode: () => this.turns.running?.mode,
      thread: () => this.thread,
      main: () => this.main,
      isOver: () => this.over,
      background: this.background,
      toldAtOnce: (text) => this.turns.tell(text, false),
    });
  }

  private turnCompleted(params: unknown): void {
    this.turns.completed(params);

    if (!this.over) {
      this.title.turnEnded();
    }
  }

  private requireLiving(): void {
    if (this.over) {
      throw new RequestError("unknownThread", "The session has ended.");
    }
  }

  private marked(mark: string): void {
    this.mark = mark;
    this.sink({ event: "mark", data: { mark } });
  }

  private lost(message: string): void {
    const detail = this.stderr();
    const wasOpen = this.thread !== "" && !this.over;

    this.over = true;
    this.servers.end();
    this.background.end();
    this.children.lost();
    this.turns.lost();
    void this.title.stop();

    if (wasOpen) {
      this.background.tasks.forgetEnded();
      this.sink({ event: "failed", data: { kind: "agent", message, detail, sessionEnded: true } });
    }
  }
}
