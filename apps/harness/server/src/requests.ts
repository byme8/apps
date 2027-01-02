import {
  type AgentCall,
  type Call,
  type ManualCall,
  isManual,
  parseCall,
  parseFrame,
} from "./calls";
import type { LimitChecks } from "./checks/limits";
import { logError } from "./log";
import type { OfferChecks } from "./checks/offers";
import { type Harness, type Outgoing, PROTOCOL_VERSION, RequestError } from "./protocol";
import type { Sessions } from "./sessions";
import type { SmallRequests } from "./small";

type Beside = { small: SmallRequests; limits: LimitChecks; offers: OfferChecks };
type Greeting = { version: number; harnesses: Harness[] };
type SessionCall = Exclude<AgentCall, { method: "stopTask" }>;
type CalledParams = Extract<AgentCall, { method: "called" }>["params"];

function errorReply(id: number, error: unknown): Outgoing {
  if (error instanceof RequestError) {
    const { code, message, detail } = error;

    return { id, error: { code, message, ...(detail ? { detail } : {}) } };
  }

  logError("a request", error);

  const message = error instanceof Error ? error.message : "The request failed.";

  return { id, error: { code: "agent", message } };
}

export class Requests {
  private greeted = false;

  constructor(
    private readonly sessions: Sessions,
    private readonly beside: Beside,
    private readonly shutdown: () => void,
  ) {}

  async reply(frame: string): Promise<Outgoing> {
    const request = parseFrame(frame);

    if (!request) {
      const message = "The frame is not a request with an id.";

      return { id: 0, error: { code: "badRequest", message } };
    }

    try {
      const result = await this.run(parseCall(request.body));

      return { id: request.id, result: result ?? {} };
    } catch (error) {
      return errorReply(request.id, error);
    }
  }

  private async run(call: Call): Promise<unknown> {
    if (!this.greeted && call.method !== "hello") {
      throw new RequestError("badRequest", "The first request must be hello.");
    }

    if (call.method === "stopTask") {
      return this.sessions.session(call.params.thread).stopTask(call.params.task);
    }

    return isManual(call) ? this.runManual(call) : this.runAgent(call);
  }

  private runManual({ method, params }: ManualCall): unknown {
    switch (method) {
      case "scenarios":
        return { scenarios: this.sessions.scenarios() };
      case "act":
        return this.sessions.manual(params.thread).act(params.act, params.speed);
      case "play":
        return this.sessions.manual(params.thread).play(params.scenario, params.speed, params.hold);
      case "playback":
        return this.sessions.manual(params.thread).playback(params.control);
      case "saveScenario":
        this.sessions.manual(params.thread).save(params.name, params.about);

        return { scenarios: this.sessions.scenarios() };
    }
  }

  private async runAgent({ method, params }: SessionCall): Promise<unknown> {
    switch (method) {
      case "hello":
        return this.greet(params.version);
      case "refresh":
        return { harnesses: await this.sessions.harnesses() };
      case "limits":
        return this.beside.limits.check(params.harness);
      case "offer":
        return this.beside.offers.check(params.harness);
      case "create":
        return this.sessions.create(params);
      case "resume":
        return this.sessions.resume(params);
      case "prompt":
        return this.sessions.prompt(params);
      case "steer":
        return this.sessions.steer(params);
      case "found":
        return this.sessions.found(params.thread, params.lookup, params.text);
      case "called":
        return this.called(params);
      case "askSmall":
        return this.beside.small.ask(params);
      case "stopSmall":
        return this.beside.small.stop(params.thread, params.purpose);
      case "answer":
        return this.sessions.answer(params.thread, params.request, params.choice);
      case "reply":
        return this.sessions.reply(params.thread, params.request, params.answers);
      case "setOption":
        return this.sessions.setOption(params.thread, params.option, params.value);
      case "interrupt":
        return this.sessions.interrupt(params.thread);
      case "close":
        return this.close(params.thread);
      case "shutdown":
        return this.end();
    }
  }

  private end(): void {
    setImmediate(this.shutdown);
  }

  private close(thread: number): unknown {
    this.beside.small.stop(thread, "topics");

    return this.sessions.close(thread);
  }

  private called({ thread, call, ...answer }: CalledParams): unknown {
    return this.sessions.called(thread, call, answer);
  }

  private async greet(version: number): Promise<Greeting> {
    if (version !== PROTOCOL_VERSION) {
      const message = `The server speaks version ${PROTOCOL_VERSION} of the protocol.`;

      throw new RequestError("badRequest", message);
    }

    this.greeted = true;

    return { version: PROTOCOL_VERSION, harnesses: await this.sessions.harnesses() };
  }
}
