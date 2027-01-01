import { randomUUID } from "node:crypto";

import type { Query, SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import {
  type AgentCommand,
  type Answer,
  type OptionValue,
  RequestError,
  type SessionOption,
} from "../../../protocol";
import { Stderr, within } from "../../process";
import type { Message, Session, Sink } from "../../provider";
import { Aside } from "../aside";
import { commandsFrom } from "../commands";
import { Messages } from "../messages";
import { Options } from "../options/options";
import { Asking } from "../permissions/asking";
import { ToolCalls } from "../tools/calls";
import { beginning } from "./beginning";
import { Input, userMessage } from "./input";
import { Mark } from "./mark";
import { interruptQuery, readToEnd, requireAccount, startQuery } from "./query";
import { Turns } from "./turns";
import type { InitMessage, Resumed, Start, Summary, SystemMessage } from "./types";

const INTERRUPT_WAIT_MS = 600;
const EXIT_WAIT_MS = 300;

export class ClaudeSession implements Session {
  private readonly input = new Input();
  private readonly sink: Sink;
  private readonly calls: ToolCalls;
  private readonly messages: Messages;
  private readonly asking: Asking;
  private readonly turns: Turns;
  private readonly aside: Aside;
  private readonly query: Query;
  private readonly reading: Promise<void>;
  private readonly marked: Mark;
  readonly read: string[];
  private session: string;
  private commands: AgentCommand[] = [];
  private sessionOptions: Options | undefined;
  private readonly complaints = new Stderr();
  private over = false;

  constructor(start: Start, resumed?: Resumed) {
    this.sink = start.sink;
    this.session = resumed?.session ?? randomUUID();
    this.marked = new Mark(resumed?.mark, start.sink);
    this.read = resumed?.read ?? [];
    this.calls = new ToolCalls(start.folder, start.sink);
    this.messages = new Messages(this.calls, start.sink);
    this.asking = new Asking(this.calls, () => this.turns.isStopping(), start.sink);
    this.aside = new Aside(() => this.session, start.sink, start.live);

    const agent = {
      interrupt: (cancelsSteered: boolean) => interruptQuery(this.query, cancelsSteered),
      stopAsking: () => this.asking.stop(),
      stderr: () => this.stderr(),
      abandon: (reason: string) => this.abandon(reason),
    };

    this.turns = new Turns(agent, start.sink, start.folder);

    this.query = startQuery({
      ...this.turns.withRuns(start),
      session: beginning(this.session, resumed),
      input: this.input,
      calls: this.calls,
      canUseTool: this.asking.ask,
      stderr: this.complaints.add,
    });

    this.reading = readToEnd(this.query, (message) => this.received(message)).then((reason) =>
      this.lost(reason),
    );
  }

  get id(): string {
    return this.session;
  }

  get mark(): string | undefined {
    return this.marked.current;
  }

  stderr(): string {
    return this.complaints.text();
  }

  async open(): Promise<void> {
    const started = await this.query.initializationResult();

    requireAccount(started.account);
    this.commands = commandsFrom(started.commands);
    this.sessionOptions = await Options.read(this.query, started);
  }

  sendCommands(): void {
    this.sink({ event: "commands", data: this.commands });
  }

  async announce(summaries: Summary[] = []): Promise<void> {
    this.sendCommands();
    summaries.forEach((data) => this.sink({ event: "summary", data }));
    await this.aside.opened(this.query);
    this.sendOptions();
  }

  options(): SessionOption[] {
    return this.sessionOptions?.list() ?? [];
  }

  prompt(message: Message): void {
    this.requireLiving();
    this.turns.begin(message.uuid, message.id);
    this.marked.begin(message.uuid);
    this.input.push(userMessage(message));
    this.aside.prompted();
  }

  steer(message: Message): void {
    this.requireLiving();
    this.turns.steer(message.uuid, message.id);
    this.input.push({ ...userMessage(message), priority: "next" });
  }

  answer(request: number, choice: string): void {
    this.asking.answer(request, choice);
  }

  reply(request: number, answers: Answer[] | null): void {
    this.asking.reply(request, answers);
  }

  async setOption(option: string, value: OptionValue): Promise<SessionOption[]> {
    this.requireLiving();
    await this.sessionOptions?.set(option, value);

    return this.options();
  }

  async interrupt(): Promise<void> {
    this.asking.stop();
    await this.turns.stop();
  }

  stopTask(task: string): Promise<void> {
    return this.turns.stopRun(task) ? Promise.resolve() : this.query.stopTask(task);
  }

  async close(): Promise<void> {
    this.over = true;
    this.asking.stop();
    this.aside.stop();
    await this.turns.closeWithin(INTERRUPT_WAIT_MS);
    this.input.end();
    this.query.close();
    await within(EXIT_WAIT_MS, this.reading);
  }

  private requireLiving(): void {
    if (this.over) {
      throw new RequestError("unknownThread", "The session has ended.");
    }
  }

  private received(message: SDKMessage): void {
    try {
      if (!this.turns.isHidden()) {
        this.messages.handle(message);
      }

      if (message.type === "system") {
        this.noticed(message);
      }

      if (message.type === "result" && !message.is_error) {
        this.renamed(message.session_id);
      }

      this.marked.noticed(message);
      this.aside.noticed(message, this.query);
      this.turns.noticed(message);

      if (message.type === "result") {
        this.turns.finished(message);
        this.aside.turnEnded(this.query);
      }
    } catch (error) {
      logError(`a message of the type ${message.type}`, error);
    }
  }

  private noticed(message: SystemMessage): void {
    if (message.subtype === "init") {
      this.started(message);
    }

    if (message.subtype === "commands_changed") {
      this.commands = commandsFrom(message.commands);
      this.sendCommands();
    }

    if (message.subtype === "status" && this.sessionOptions?.noticeMode(message.permissionMode)) {
      this.sendOptions();
    }
  }

  private started({ session_id, permissionMode, fast_mode_state }: InitMessage): void {
    const modeChanged = this.sessionOptions?.noticeMode(permissionMode);
    const fastChanged = this.sessionOptions?.noticeFast(fast_mode_state);

    this.renamed(session_id);

    if (modeChanged || fastChanged) {
      this.sendOptions();
    }
  }

  private renamed(session: string): void {
    if (session !== this.session) {
      this.session = session;
      this.marked.forget();
      this.sink({ event: "session", data: { session } });
    }
  }

  private sendOptions(): void {
    this.sink({ event: "options", data: this.options() });
  }

  private abandon(reason: string): void {
    this.lost(reason);
    this.input.end();
    this.query.close();
  }

  private lost(message: string): void {
    this.asking.stop();
    this.aside.stop();
    this.turns.lost();

    if (this.over || !this.sessionOptions) {
      return;
    }

    const detail = this.stderr();

    this.over = true;
    this.sink({ event: "failed", data: { kind: "agent", message, detail, sessionEnded: true } });
  }
}
