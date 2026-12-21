import { randomUUID } from "node:crypto";

import type { Query, SDKMessage, SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

import { logError } from "../../../log";
import { type Answer, type OptionValue, RequestError, type SessionOption } from "../../../protocol";
import { endOf } from "../../../text";
import type { Session, Sink } from "../../provider";
import { Messages } from "../messages";
import { Options } from "../options/options";
import { Asking } from "../permissions/asking";
import { ToolCalls } from "../tools/calls";
import { Input } from "./input";
import { isSignedOut, startQuery } from "./query";
import { type Turn, ending, ends, newTurn } from "./turn";
import { startedInTime, within } from "./waiting";

type SystemMessage = Extract<SDKMessage, { type: "system" }>;

const STDERR_KEPT = 16 * 1024;
const INTERRUPT_WAIT_MS = 600;
const EXIT_WAIT_MS = 300;

export class ClaudeSession implements Session {
  readonly id = randomUUID();
  private readonly input = new Input();
  private readonly messages: Messages;
  private readonly asking: Asking;
  private readonly query: Query;
  private readonly reading: Promise<void>;
  private sessionOptions: Options | undefined;
  private turn: Turn | undefined;
  private stderr = "";
  private over = false;

  private constructor(
    cli: string,
    folder: string,
    private readonly sink: Sink,
  ) {
    const calls = new ToolCalls(folder, sink);
    const isStopping = () => this.turn?.interrupted === true;

    this.messages = new Messages(calls, sink);
    this.asking = new Asking(calls, isStopping, sink);

    this.query = startQuery({
      cli,
      folder,
      sessionId: this.id,
      input: this.input,
      canUseTool: this.asking.ask,
      stderr: (said) => {
        this.stderr = endOf(this.stderr + said, STDERR_KEPT);
      },
    });

    this.reading = this.read();
  }

  static async start(cli: string, folder: string, sink: Sink): Promise<ClaudeSession> {
    const session = new ClaudeSession(cli, folder, sink);

    try {
      await startedInTime(session.open(), () => session.stderr.trim());

      return session;
    } catch (error) {
      await session.close();

      if (error instanceof RequestError) {
        throw error;
      }

      const message = error instanceof Error ? error.message : "The session did not start.";

      throw new RequestError("agent", message, session.stderr.trim());
    }
  }

  options(): SessionOption[] {
    return this.sessionOptions?.list() ?? [];
  }

  prompt(text: string): void {
    this.requireLiving();

    if (this.turn) {
      throw new RequestError("badRequest", "A turn is already running.");
    }

    const uuid = randomUUID();

    this.turn = newTurn(uuid);

    this.input.push({
      type: "user",
      message: { role: "user", content: text },
      parent_tool_use_id: null,
      uuid,
    });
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

    if (!this.turn) {
      return;
    }

    this.turn.interrupted = true;
    await this.stopQuery();
  }

  async close(): Promise<void> {
    this.over = true;

    if (this.turn) {
      const { done } = this.turn;

      void this.interrupt();
      await within(INTERRUPT_WAIT_MS, done);
    }

    this.input.end();
    this.query.close();
    await within(EXIT_WAIT_MS, this.reading);
  }

  private async open(): Promise<void> {
    const started = await this.query.initializationResult();

    if (isSignedOut(started.account)) {
      throw new RequestError("signIn", "Claude Code has no account to work with.");
    }

    this.sessionOptions = await Options.read(this.query, started);
  }

  private requireLiving(): void {
    if (this.over) {
      throw new RequestError("unknownThread", "The session has ended.");
    }
  }

  private async stopQuery(): Promise<void> {
    await this.query.interrupt().catch((error: unknown) => logError("an interrupt", error));
  }

  private async read(): Promise<void> {
    let reason = "The process has ended.";

    try {
      for await (const message of this.query) {
        this.received(message);
      }
    } catch (error) {
      if (error instanceof Error) {
        reason = error.message;
      }
    }

    this.lost(reason);
  }

  private received(message: SDKMessage): void {
    try {
      this.messages.handle(message);

      if (message.type === "system") {
        this.noticed(message);
      }

      if (message.type === "result") {
        this.finished(message);
      }
    } catch (error) {
      logError(`a message of the type ${message.type}`, error);
    }
  }

  private noticed(message: SystemMessage): void {
    if (message.subtype === "init") {
      const modeChanged = this.sessionOptions?.noticeMode(message.permissionMode);
      const fastChanged = this.sessionOptions?.noticeFast(message.fast_mode_state);

      if (modeChanged || fastChanged) {
        this.sendOptions();
      }

      if (this.turn?.interrupted) {
        void this.stopQuery();
      }
    }

    if (message.subtype === "status" && this.sessionOptions?.noticeMode(message.permissionMode)) {
      this.sendOptions();
    }
  }

  private sendOptions(): void {
    this.sink({ event: "options", data: this.options() });
  }

  private finished(result: SDKResultMessage): void {
    const turn = this.turn;

    if (!turn || !ends(result, turn)) {
      return;
    }

    const end = ending(result, turn, this.stderr.trim());

    if (end.event === "failed") {
      this.asking.stop();
    }

    this.turn = undefined;
    this.sink(end);
    turn.finish();
  }

  private lost(message: string): void {
    this.asking.stop();
    this.turn?.finish();

    if (this.over || !this.sessionOptions) {
      return;
    }

    this.over = true;

    const detail = this.stderr.trim();

    this.sink({ event: "failed", data: { kind: "agent", message, detail, sessionEnded: true } });
  }
}
