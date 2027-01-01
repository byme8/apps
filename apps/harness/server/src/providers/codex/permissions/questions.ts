import { fits } from "../../../outgoing";
import type { Answer, Question, ToolPatch, ToolStatus } from "../../../protocol";
import { answerText, requireAnswers } from "../../checks";
import type { Sink } from "../../provider";
import { DECLINED, answeredText, askedText, titleOf } from "../../questions";
import type { Link } from "../link/link";
import type { FrameId, ItemTold } from "../link/types";
import { said } from "../tools/results";
import type { Rows } from "../tools/rows";
import { type Aside, asideOf, asideReply } from "./aside";
import { inputAsked } from "./types";

type Waiting = { frame: FrameId; ids: string[] };
type Open = { row: string; questions: Question[] } & ({ waiting: Waiting } | { aside: Aside });

type Refused = { questions: Question[]; why: string; status: ToolStatus };

type Desk = {
  rows: Rows;
  sink: Sink;
  link: () => Link;
  nextRequest: () => number;
  isStopping: () => boolean;
  tell: (text: string, wakes: boolean) => void;
};

const NO_ANSWERS = { answers: {} };
const TOO_LARGE = "These questions were too large to show, so they were not asked.";

const SECRET =
  "Codex asked for a secret. Harness stores what you answer, so the question was declined.";

function toolOf({ row, questions }: Open): ToolPatch {
  const content = said(askedText(questions));

  return { id: row, title: titleOf(questions), kind: "question", content, status: "pending" };
}

export class Questions {
  private readonly open = new Map<number, Open>();

  constructor(private readonly desk: Desk) {}

  ask(frame: FrameId, params: unknown): void {
    const asked = inputAsked.parse(params);

    const questions = asked.questions.map(({ header, question, options }): Question => {
      return { header, text: question, multiple: false, choices: options ?? [] };
    });

    const row = `question-${asked.itemId}`;
    const waiting = { frame, ids: asked.questions.map(({ id }) => id) };

    if (asked.questions.some(({ isSecret }) => isSecret)) {
      this.refuse(frame, row, { questions, why: SECRET, status: "declined" });
    } else if (questions.length === 0 || this.desk.isStopping()) {
      this.desk.link().reply(frame, NO_ANSWERS);
    } else if (!this.show({ row, questions, waiting })) {
      this.refuse(frame, row, { questions: [], why: TOO_LARGE, status: "failed" });
    }
  }

  readonly askAside = (item: ItemTold): boolean => {
    const aside = asideOf(item);
    const { id, questions } = aside;

    return !this.desk.isStopping() && this.show({ row: `question-${id}`, questions, aside });
  };

  reply(request: number, answers: Answer[] | null): void {
    const open = this.open.get(request);

    if (!open) {
      return;
    }

    const { row, questions } = open;

    if (answers) {
      requireAnswers(questions, answers);
    }

    this.open.delete(request);
    this.deliver(open, answers);

    if (answers) {
      const content = said(answeredText(questions, answers));

      this.desk.rows.show({ id: row, status: "completed", content });
    } else {
      const content = [...said(askedText(questions)), ...said(DECLINED)];

      this.desk.rows.show({ id: row, status: "declined", content });
    }
  }

  resolved(frame: FrameId): void {
    for (const [request, open] of this.open) {
      if ("waiting" in open && open.waiting.frame === frame) {
        this.withdrawn(request, open);
      }
    }
  }

  stop(): void {
    for (const open of this.open.values()) {
      this.release(open);
    }

    this.open.clear();
  }

  withdraw(isAsideToo: boolean): void {
    for (const [request, open] of this.open) {
      if ("waiting" in open || isAsideToo) {
        this.release(open);
        this.withdrawn(request, open);
      }
    }
  }

  showAgain(): void {
    for (const [request, open] of this.open) {
      this.tell(request, open);
    }
  }

  forget(): void {
    this.open.clear();
  }

  private show(open: Open): boolean {
    const { questions } = open;

    if (!fits({ tool: toolOf(open), questions })) {
      return false;
    }

    const request = this.desk.nextRequest();

    this.open.set(request, open);
    this.tell(request, open);

    return true;
  }

  private tell(request: number, open: Open): void {
    const { questions } = open;

    this.desk.sink({ event: "question", data: { request, tool: toolOf(open), questions } });
  }

  private deliver(open: Open, answers: Answer[] | null): void {
    if ("aside" in open) {
      const texts = open.questions.map((_, at) => {
        const answer = answers?.[at];

        return answer ? answerText(answer) : DECLINED;
      });

      this.desk.tell(asideReply(open.aside, texts), answers !== null);

      return;
    }

    const { frame, ids } = open.waiting;

    const given = (answers ?? []).map(({ labels, other }, at) => {
      return [ids[at], { answers: other === undefined ? labels : [...labels, other] }];
    });

    this.desk.link().reply(frame, { answers: Object.fromEntries(given) });
  }

  private release(open: Open): void {
    if ("waiting" in open) {
      this.desk.link().reply(open.waiting.frame, NO_ANSWERS);
    }
  }

  private refuse(frame: FrameId, id: string, { questions, why, status }: Refused): void {
    const content = [...said(askedText(questions)), ...said(why)];

    this.desk.link().reply(frame, NO_ANSWERS);
    this.desk.rows.show({ id, title: titleOf(questions), kind: "question", status, content });
  }

  private withdrawn(request: number, { row }: Open): void {
    this.open.delete(request);
    this.desk.sink({ event: "questionClosed", data: { request } });
    this.desk.rows.show({ id: row, status: "withdrawn" });
  }
}
