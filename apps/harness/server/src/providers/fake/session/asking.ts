import type { Question, ToolPatch } from "../../../protocol";
import { choicesFor } from "../options/allowed";
import type { Card } from "../script/step";
import type { Pace } from "./pace";
import type { OpenRequests } from "./requests";
import type { Stage } from "./stage";

export type Opened<Given> = { given: Promise<Given | undefined>; withdraw: () => void };

type Asked<Given> = { request: number; given: Promise<Given | undefined> };
type ClosedEvent = "permissionClosed" | "questionClosed";

type Pending<Given> = {
  tool: ToolPatch;
  title: string;
  wording: string;
  asked: Asked<Given>;
  requests: OpenRequests<unknown, Given>;
  event: ClosedEvent;
};

function wordingFor({ kind, before, run }: Card): string {
  switch (kind) {
    case "read":
      return "Allow reading this?";
    case "edit": {
      const changes = before.some((item) => item.kind === "diff" && item.value.old !== undefined);

      return changes ? "Allow this change?" : "Allow creating this file?";
    }
    case "delete":
      return "Allow deleting this?";
    case "move":
      return "Allow moving this?";
    case "search":
      return "Allow this search?";
    case "execute":
      return `Allow running this ${run ? "script" : "command"}?`;
    case "fetch":
      return "Allow fetching this?";
    case "switchMode":
      return "Allow switching to another mode?";
    default:
      return "Allow this?";
  }
}

export class Asking {
  constructor(
    private readonly stage: Stage,
    private readonly pace: Pace,
  ) {}

  async permission(tool: ToolPatch, card: Card): Promise<Opened<string>> {
    await this.pace.step();

    const requests = this.stage.requests.permissions;
    const choices = choicesFor(card);
    const asked = requests.open(choices, this.pace.signal);

    this.stage.sink({ event: "permission", data: { request: asked.request, tool, choices } });

    return this.opened({
      tool,
      title: card.title,
      wording: wordingFor(card),
      asked,
      requests,
      event: "permissionClosed",
    });
  }

  async questions(tool: ToolPatch, questions: Question[]) {
    await this.pace.step();

    const requests = this.stage.requests.questions;
    const asked = requests.open(questions, this.pace.signal);
    const wording = questions.map(({ text }) => text).join(" ");

    this.stage.sink({ event: "question", data: { request: asked.request, tool, questions } });

    return this.opened({
      tool,
      title: tool.title ?? wording,
      wording,
      asked,
      requests,
      event: "questionClosed",
    });
  }

  async given<Given>(
    { given, withdraw }: Opened<Given>,
    after: number | undefined,
  ): Promise<Given | undefined> {
    if (after !== undefined) {
      await Promise.race([given, this.pace.pause(after)]);
      withdraw();
    }

    return given;
  }

  private opened<Given>(pending: Pending<Given>): Opened<Given> {
    const { tool, title, wording, asked, requests, event } = pending;
    const { request, given } = asked;
    const { work, sink } = this.stage;

    const withdraw = () => {
      if (requests.settle(request, undefined)) {
        sink({ event, data: { request } });
      }
    };

    const life = this.pace;

    work.opened({ id: tool.id, request, title, asked: wording, life, withdraw });

    return { given: given.finally(() => work.closed(tool.id)), withdraw };
  }
}
